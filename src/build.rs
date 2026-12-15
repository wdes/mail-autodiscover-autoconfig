use anyhow::Result;
use vergen_gitcl::{Build, Cargo, Emitter, Gitcl, Rustc};

pub fn main() -> Result<()> {
    // NOTE: See the Emitter documentation for configuration options.
    let build = Build::all_build();
    let cargo = Cargo::all_cargo();
    let gitcl = Gitcl::all_git();
    let rustc = Rustc::all_rustc();

    Emitter::default()
        .add_instructions(&build)?
        .add_instructions(&cargo)?
        .add_instructions(&gitcl)?
        .add_instructions(&rustc)?
        .emit()?;
    Ok(())
}
