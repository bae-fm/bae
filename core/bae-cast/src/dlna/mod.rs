//! UPnP/DLNA control point.
//!
//! bae plays to UPnP MediaRenderers — AV receivers, smart TVs, network streamers
//! — as a second flavor of remote renderer beside Cast. Same shape: discover
//! devices ([`discovery`]), hand the renderer a URL it fetches over HTTP, and
//! drive it with transport commands, polling for position. The renderer fetches
//! and decodes the audio itself; bae is the control point and the HTTP source.
//!
//! Control is SOAP over HTTP: the four AVTransport transport actions plus
//! RenderingControl volume, with position read by polling `GetPositionInfo`.
//! [`soap`] builds each envelope and parses the poll responses as pure string
//! work; [`channel::DlnaChannel`] carries them over blocking HTTP and presents
//! the renderer as the shared [`bae_playback::renderer::RendererChannel`], including the
//! end-of-track inference UPnP's reason-less STOPPED requires.

pub(crate) mod channel;
// SSDP needs multicast, which the build that finds receivers through the
// system's Bonjour service (`system_bonjour`) cannot use.
#[cfg(not(system_bonjour))]
pub(crate) mod discovery;
pub(crate) mod soap;

pub(crate) use channel::DlnaChannel;
#[cfg(not(system_bonjour))]
pub(crate) use discovery::DlnaDiscovery;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
