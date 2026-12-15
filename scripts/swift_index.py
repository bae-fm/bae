"""Reads the names a Swift file uses, from the index store the compiler writes
when it compiles with `swift.index_while_building`.

The compiler records each occurrence of a symbol in each file it compiles, with
the symbol's USR, which is the symbol's mangled name: a use of the property
`title` of `BaeBridge.BridgeAlbum` is an occurrence of the USR
`s:9BaeBridge0A5AlbumV5titleSSvp`. The index store's own library,
libIndexStore.dylib of the Xcode toolchain, reads the store.
"""

from __future__ import annotations

import ctypes
import subprocess
from dataclasses import dataclass
from pathlib import Path

# indexstore.h's roles and record kinds.
ROLE_DEFINITION = 1 << 1
ROLE_REFERENCE = 1 << 2
DEPENDENCY_RECORD = 2


@dataclass(frozen=True)
class Use:
    """A member the file looks up: `name` in the type mangled as `context`."""

    context: str
    name: str


class _String(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("length", ctypes.c_size_t)]

    def text(self) -> str:
        return ctypes.string_at(self.data, self.length).decode() if self.length else ""


_APPLIER = ctypes.CFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
_UNIT_APPLIER = ctypes.CFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, _String)


def _library() -> ctypes.CDLL:
    developer = subprocess.run(
        ["xcode-select", "-p"], check=True, capture_output=True, text=True
    ).stdout.strip()
    lib = ctypes.CDLL(
        f"{developer}/Toolchains/XcodeDefault.xctoolchain/usr/lib/libIndexStore.dylib"
    )
    pointer = ctypes.c_void_p
    lib.indexstore_store_create.restype = pointer
    lib.indexstore_store_create.argtypes = [ctypes.c_char_p, ctypes.POINTER(pointer)]
    lib.indexstore_store_units_apply_f.argtypes = [pointer, ctypes.c_uint, pointer, _UNIT_APPLIER]
    lib.indexstore_unit_reader_create.restype = pointer
    lib.indexstore_unit_reader_create.argtypes = [pointer, ctypes.c_char_p, ctypes.POINTER(pointer)]
    lib.indexstore_unit_reader_dependencies_apply_f.argtypes = [pointer, pointer, _APPLIER]
    lib.indexstore_unit_dependency_get_kind.restype = ctypes.c_int
    lib.indexstore_unit_dependency_get_kind.argtypes = [pointer]
    lib.indexstore_unit_dependency_get_name.restype = _String
    lib.indexstore_unit_dependency_get_name.argtypes = [pointer]
    lib.indexstore_unit_dependency_get_filepath.restype = _String
    lib.indexstore_unit_dependency_get_filepath.argtypes = [pointer]
    lib.indexstore_record_reader_create.restype = pointer
    lib.indexstore_record_reader_create.argtypes = [pointer, ctypes.c_char_p, ctypes.POINTER(pointer)]
    lib.indexstore_record_reader_occurrences_apply_f.argtypes = [pointer, pointer, _APPLIER]
    lib.indexstore_occurrence_get_roles.restype = ctypes.c_uint64
    lib.indexstore_occurrence_get_roles.argtypes = [pointer]
    lib.indexstore_occurrence_get_symbol.restype = pointer
    lib.indexstore_occurrence_get_symbol.argtypes = [pointer]
    lib.indexstore_symbol_get_usr.restype = _String
    lib.indexstore_symbol_get_usr.argtypes = [pointer]
    return lib


def _each_unit(lib, store) -> list[_String]:
    names: list[str] = []

    def collect(_context, name):
        names.append(name.text())
        return True

    lib.indexstore_store_units_apply_f(store, 0, None, _UNIT_APPLIER(collect))
    return names


def usrs(stores: list[Path]) -> dict[str, set[str]]:
    """The USR of each symbol that each source file refers to, by the source's
    path as the compile recorded it, over the index `stores`.

    A file the compile wrote a record for names its symbols there; a
    definition is no use."""
    lib = _library()
    found: dict[str, set[str]] = {}
    for path in stores:
        error = ctypes.c_void_p()
        store = lib.indexstore_store_create(str(path).encode(), ctypes.byref(error))
        if not store:
            raise SystemExit(f"{path}: it is no index store.")
        for unit in _each_unit(lib, store):
            reader = lib.indexstore_unit_reader_create(store, unit.encode(), ctypes.byref(error))
            if not reader:
                raise SystemExit(f"{path}: the unit {unit} is unreadable.")
            records: list[tuple[str, str]] = []

            def dependency(_context, dep):
                if lib.indexstore_unit_dependency_get_kind(dep) == DEPENDENCY_RECORD:
                    records.append(
                        (
                            lib.indexstore_unit_dependency_get_name(dep).text(),
                            lib.indexstore_unit_dependency_get_filepath(dep).text(),
                        )
                    )
                return True

            lib.indexstore_unit_reader_dependencies_apply_f(reader, None, _APPLIER(dependency))
            for record, source in records:
                if not record:
                    # A file the unit reads that has no record, such as a
                    # system module's interface.
                    continue
                record_reader = lib.indexstore_record_reader_create(
                    store, record.encode(), ctypes.byref(error)
                )
                if not record_reader and not source.endswith(".swift"):
                    # A module the compile imports has its record in its own
                    # compile's store.
                    continue
                if not record_reader:
                    raise SystemExit(f"{path}: the record {record} of {source} is unreadable.")
                symbols = found.setdefault(source, set())

                def occurrence(_context, occurrence):
                    roles = lib.indexstore_occurrence_get_roles(occurrence)
                    if roles & ROLE_REFERENCE:
                        symbol = lib.indexstore_occurrence_get_symbol(occurrence)
                        symbols.add(lib.indexstore_symbol_get_usr(symbol).text())
                    return True

                lib.indexstore_record_reader_occurrences_apply_f(
                    record_reader, None, _APPLIER(occurrence)
                )
    return found


def demangled(usrs: set[str]) -> dict[str, str]:
    """Each Swift USR of `usrs` and the declaration it names, as swift-demangle
    shows it, such as `BaeBridge.BridgeAlbum.title : Swift.String`. A USR of
    another language has none."""
    ordered = sorted(usr for usr in usrs if usr.startswith("s:"))
    if not ordered:
        return {}
    shown = subprocess.run(
        ["xcrun", "swift-demangle", "--compact"],
        input="".join(f"$s{usr[2:]}\n" for usr in ordered),
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    if len(shown) != len(ordered):
        raise SystemExit("swift-demangle printed a line count that differs from the names it read.")
    return dict(zip(ordered, shown))


def member(shown: str) -> Use | None:
    """The member that a demangled declaration names, in its type, or None for
    a declaration that is no member of a type, such as a function or a type."""
    # `Module.Type.name : Type` for a property; `Module.Type.name(...) -> Type`
    # for a case or a function.
    head = shown.split(" : ", 1)[0].split("(", 1)[0]
    context, dot, name = head.rpartition(".")
    if not dot or not context or not name:
        return None
    return Use(context, name)


def uses(stores: list[Path]) -> dict[str, set[Use]]:
    """The members that each source file refers to, over the index `stores`,
    by the source's path as the compile recorded it."""
    by_source = usrs(stores)
    shown = demangled({usr for found in by_source.values() for usr in found})
    result = {}
    for source, found in by_source.items():
        members = {member(shown[usr]) for usr in found if usr in shown}
        result[source] = {use for use in members if use is not None}
    return result
