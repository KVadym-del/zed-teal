use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

const SERVER: &str = "teal-language-server";

struct TealExtension;

impl zed::Extension for TealExtension {
    fn new() -> Self {
        TealExtension
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let command = binary
            .as_ref()
            .and_then(|binary| binary.path.clone())
            .or_else(|| worktree.which(SERVER))
            .or_else(|| match zed::current_platform().0 {
                zed::Os::Windows => worktree.which(&format!("{SERVER}.bat")),
                _ => None,
            })
            .ok_or_else(|| {
                format!(
                    "{SERVER} was not found on PATH. Install it with \
                     `luarocks install {SERVER}`, or set \
                     lsp.{SERVER}.binary.path in Zed settings."
                )
            })?;

        let args = binary
            .as_ref()
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_default();

        let mut env = worktree.shell_env();
        if let Some(extra) = binary.and_then(|binary| binary.env) {
            env.extend(extra);
        }

        Ok(zed::Command { command, args, env })
    }
}

zed::register_extension!(TealExtension);
