//! The offline edition's fixed restrictions (OFFLINE.md). They are compiled in: no preference,
//! profile, policy file, environment variable or argument is read here, so none can lift them.

/// True in every program built from this workspace. It is false only while this crate's own unit
/// tests run, which start stand-in programs to test the code behind the blocks.
pub const HANDOFF_BLOCKED: bool = !cfg!(test);

/// Why a request was refused.
pub const NO_NETWORK: &str = "this offline edition of SolidCraft makes no network requests";

/// Why a file was not handed to another program.
pub const NO_HANDOFF: &str = "this offline edition of SolidCraft does not start other programs; save the file and open it yourself";

/// Why the control channel, MCP and AI agents are refused.
pub const NO_AGENTS: &str = "agent access, MCP and the control channel are removed from this offline edition of SolidCraft";

/// `Err` with [`NO_HANDOFF`] in a shipped program.
pub fn refuse_handoff() -> Result<(), String> {
    if HANDOFF_BLOCKED { Err(NO_HANDOFF.into()) } else { Ok(()) }
}
