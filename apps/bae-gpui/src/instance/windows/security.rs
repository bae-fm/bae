use std::ffi::{c_void, OsStr};
use std::io;
use std::mem::{size_of, size_of_val};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null_mut;

use super::permission;

use windows_sys::Win32::{
    Foundation::{LocalFree, HANDLE, INVALID_HANDLE_VALUE},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
        },
        GetAce, GetTokenInformation, TokenUser, ACCESS_ALLOWED_ACE, ACE_HEADER, ACL,
        DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES,
        TOKEN_QUERY, TOKEN_USER,
    },
    System::{
        SystemServices::ACCESS_ALLOWED_ACE_TYPE,
        Threading::{
            GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
};

pub(super) fn wide(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut units: Vec<_> = value.encode_wide().collect();
    if units.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Windows path contains a NUL"));
    }
    units.push(0);
    Ok(units)
}

/// Takes a handle returned by Win32 after checking both common failure values.
pub(super) fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // The caller passes a newly acquired handle and gives up its ownership.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

struct LocalMemory(*mut c_void);

impl Drop for LocalMemory {
    fn drop(&mut self) {
        // Win32 allocated this memory through LocalAlloc and gave it to us.
        if !unsafe { LocalFree(self.0) }.is_null() {
            tracing::error!(error = %io::Error::last_os_error(), "could not release Windows security data");
        }
    }
}

pub(super) fn current_sid() -> io::Result<String> {
    token_sid(&current_token()?)
}

pub(super) fn current_token() -> io::Result<OwnedHandle> {
    // GetCurrentProcess returns a pseudohandle which must stay unowned.
    process_token(unsafe { GetCurrentProcess() })
}

pub(super) fn authenticate(pid: u32, expected: &str) -> io::Result<OwnedHandle> {
    if pid == 0 || pid == u32::MAX {
        return Err(permission("the local launch peer has an invalid process ID"));
    }
    // A query handle lets us read the process token without modifying the process.
    let process = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })?;
    let token = process_token(process.as_raw_handle())?;
    if token_sid(&token)? != expected {
        return Err(permission("the local launch peer belongs to another user"));
    }
    Ok(process)
}

fn process_token(process: HANDLE) -> io::Result<OwnedHandle> {
    let mut token = null_mut();
    // Win32 writes a new query handle to the provided output on success.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    owned(token)
}

fn token_sid(token: &OwnedHandle) -> io::Result<String> {
    // TOKEN_USER and its SID require at most SECURITY_MAX_SID_SIZE beyond
    // the header. The buffer aligns the header and exceeds that bound.
    let mut record = [0_usize; 32];
    let mut written = 0;
    // The buffer stays live while Windows writes the header and SID into it.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            record.as_mut_ptr().cast(),
            size_of_val(&record) as u32,
            &mut written,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    // The successful query initialized a TOKEN_USER with a SID in the buffer.
    sid_string(unsafe { (*record.as_ptr().cast::<TOKEN_USER>()).User.Sid })
}

fn sid_string(sid: PSID) -> io::Result<String> {
    let mut text = null_mut();
    // The caller supplies a SID from a live Win32 security record.
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _memory = LocalMemory(text.cast());
    let mut length = 0;
    // Win32 returned a NUL-terminated UTF-16 string allocated by LocalAlloc.
    let units = unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
        std::slice::from_raw_parts(text, length)
    };
    String::from_utf16(units).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub(super) struct PrivateAccess(LocalMemory);

impl PrivateAccess {
    pub(super) fn new(sid: &str) -> io::Result<Self> {
        Self::directory(sid, false)
    }

    pub(super) fn directory(sid: &str, inherit: bool) -> io::Result<Self> {
        let flags = if inherit { "OICI" } else { "" };
        let text = wide(OsStr::new(&format!("O:{sid}D:P(A;{flags};GA;;;{sid})")))?;
        let mut descriptor = null_mut();
        // Win32 reads the NUL-terminated SDDL and returns an allocated descriptor.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                text.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(LocalMemory(descriptor)))
    }

    pub(super) fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0 .0,
            bInheritHandle: 0,
        }
    }
}

pub(super) fn verify_private(file: &OwnedHandle, sid: &str) -> io::Result<()> {
    let mut owner = null_mut();
    let mut acl: *mut ACL = null_mut();
    let mut descriptor = null_mut();
    // The owner and ACL point into the descriptor Win32 allocates on success.
    let status = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            &mut acl,
            null_mut(),
            &mut descriptor,
        )
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let _descriptor = LocalMemory(descriptor);
    let refused = || permission("the local launch scope must belong to this user alone");
    // A null DACL grants broad access. A private scope has one allow entry.
    if owner.is_null()
        || acl.is_null()
        || unsafe { (*acl).AceCount } != 1
        || sid_string(owner)? != sid
    {
        return Err(refused());
    }
    let mut ace = null_mut();
    // The descriptor keeps the ACL and its access-control entry live.
    if unsafe { GetAce(acl, 0, &mut ace) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // Check the kind before interpreting the variable-sized SID within the entry.
    if ace.is_null()
        || unsafe { (*ace.cast::<ACE_HEADER>()).AceType } as u32 != ACCESS_ALLOWED_ACE_TYPE
    {
        return Err(refused());
    }
    let entry = ace.cast::<ACCESS_ALLOWED_ACE>();
    // The first word of the SID is inside the live access-control entry.
    if sid_string(unsafe { (&raw mut (*entry).SidStart).cast() })? != sid {
        return Err(refused());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_pipe_peer_check_refuses_a_different_sid() {
        let local = current_sid().unwrap();
        let pid = std::process::id();
        authenticate(pid, &local).unwrap();
        let error = authenticate(pid, "S-1-5-7").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }
}
