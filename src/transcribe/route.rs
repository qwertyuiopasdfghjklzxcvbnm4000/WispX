use super::{
    ChatGpt, TranscribeError,
    auth::{self, AuthMode},
    cleanup::join_context,
};
use crate::{
    audio::opus,
    local::{EngineState, Models, Whisper},
    settings::{Mode, Settings},
};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Blocked {
    #[error("Sign in to the Codex app first")]
    NoLogin,
    #[error("Choose a speech model in WispX first")]
    NoModel,
    #[error("The speech engine is missing. Open WispX to fix it")]
    NoEngine,
    #[error("WispX is still getting ready. Try again in a moment")]
    Starting,
}

#[derive(Clone)]
pub enum Route {
    Local(Whisper),
    Cloud(ChatGpt),
}
impl Route {
    pub fn choose(settings: &Settings, models: &Models, client: &ChatGpt) -> Result<Self, Blocked> {
        Self::choose_with(settings, models, client, || auth::login().is_some())
    }
    fn choose_with(
        settings: &Settings,
        models: &Models,
        client: &ChatGpt,
        signed_in: impl FnOnce() -> bool,
    ) -> Result<Self, Blocked> {
        match settings.mode {
            Mode::Cloud if signed_in() => Ok(Self::Cloud(client.clone())),
            Mode::Cloud => Err(Blocked::NoLogin),
            Mode::Local => match (&models.engine, models.whisper(settings)) {
                (_, Some(whisper)) => Ok(Self::Local(whisper)),
                _ if models.selected(settings).is_none() => Err(Blocked::NoModel),
                (EngineState::Looking, _) => Err(Blocked::Starting),
                _ => Err(Blocked::NoEngine),
            },
        }
    }
    pub fn mode(&self) -> Mode {
        match self {
            Self::Local(_) => Mode::Local,
            Self::Cloud(_) => Mode::Cloud,
        }
    }
    pub fn reads_nearby_text(&self, settings: &Settings) -> bool {
        self.sends_nearby_text(settings, || auth::login().map(|login| login.mode))
    }
    fn sends_nearby_text(
        &self,
        settings: &Settings,
        login: impl FnOnce() -> Option<AuthMode>,
    ) -> bool {
        self.mode() == Mode::Cloud
            && settings.cleanup
            && settings.cleanup_context
            && login() == Some(AuthMode::ChatGpt)
    }
    pub fn transcribe(
        &self,
        pcm: &[i16],
        duration_ms: u64,
        language: &str,
        cancelled: &AtomicBool,
    ) -> Result<String, TranscribeError> {
        match self {
            Self::Local(whisper) => Ok(whisper.transcribe(pcm, language, cancelled)?),
            Self::Cloud(client) => client.transcribe(&opus::encode(pcm)?, duration_ms, language),
        }
    }
    pub fn finish(&self, text: String, settings: &Settings, surrounding: &str) -> String {
        match self {
            Self::Local(_) => text,
            Self::Cloud(client) => {
                let text =
                    client.cleanup(text, settings.cleanup, surrounding, &settings.dictionary);
                join_context(text, surrounding)
            }
        }
    }
}

pub fn status(settings: &Settings, models: &Models) -> Option<&'static str> {
    (settings.mode == Mode::Local).then(|| match models.selected(settings) {
        _ if matches!(models.engine, EngineState::Missing) => {
            "⚠ The speech engine is missing. Open WispX"
        }
        Some(_) => "✓ Transcribing on this computer",
        None => "⚠ Choose a speech model in WispX",
    })
}

pub fn account() -> &'static str {
    if auth::login().is_some() {
        "✓ Using your ChatGPT login from Codex"
    } else {
        "⚠ Not signed in. Open Codex and sign in"
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::local::{
        Update,
        download::tests::Folder,
        engine::{Engine, Origin, tests::script},
        library::Library,
    };
    use std::{fs, sync::Arc};

    fn models(folder: &Folder) -> Models {
        let root = folder.0.join("models");
        let model = [0x6767_6d6c_u32.to_le_bytes(), 51_865_u32.to_le_bytes()].concat();
        fs::create_dir_all(root.join("imported")).expect("folder");
        fs::write(root.join("imported/Mine.bin"), model).expect("model");
        Models::new(Library::at(root), || Ok(None), Arc::new(|_, _| {}))
    }
    fn found(folder: &Folder) -> Update {
        let program = script(&folder.0, "cat > /dev/null; echo 'um, wispx  works'");
        Update::Engine(Some(Engine::new(program, Origin::System)))
    }
    fn unread() -> bool {
        panic!("local mode must not read the login")
    }

    #[test]
    fn local_mode_never_reads_the_login_or_falls_back_to_the_cloud() {
        let folder = Folder::new();
        let mut models = models(&folder);
        let client = ChatGpt::default();
        let mut settings = Settings {
            dictionary: vec!["WispX".into()],
            ..Settings::default()
        };
        assert!(settings.cleanup && settings.cleanup_context);
        let choose = |settings: &Settings, models: &Models| {
            Route::choose_with(settings, models, &client, unread)
        };
        assert_eq!(choose(&settings, &models).err(), Some(Blocked::NoModel));
        settings.model = "imported/Mine".into();
        assert_eq!(choose(&settings, &models).err(), Some(Blocked::Starting));
        models.update(0, Update::Engine(None));
        assert_eq!(choose(&settings, &models).err(), Some(Blocked::NoEngine));
        models.update(0, found(&folder));
        let route = choose(&settings, &models).expect("ready");
        assert_eq!(route.mode(), Mode::Local);

        settings.mode = Mode::Cloud;
        assert_eq!(route.mode(), Mode::Local, "a route keeps its mode");
        assert!(!route.sends_nearby_text(&settings, || panic!("no login needed")));
        let text = route.transcribe(&[0; 1600], 100, "en", &AtomicBool::new(false));
        let text = text.expect("transcribed here");
        assert_eq!(text, "um, WispX works");
        assert_eq!(
            route.finish(text, &settings, "the[cursor]"),
            "um, WispX works"
        );

        script(&folder.0, "cat > /dev/null; exit 9");
        let failed = route.transcribe(&[0; 1600], 100, "en", &AtomicBool::new(false));
        assert!(
            matches!(failed, Err(TranscribeError::Local(_))),
            "{failed:?}"
        );
    }

    #[test]
    fn the_cloud_needs_a_login_and_nearby_text_needs_cleanup() {
        let folder = Folder::new();
        let models = models(&folder);
        let client = ChatGpt::default();
        let mut settings = Settings {
            mode: Mode::Cloud,
            model: "imported/Mine".into(),
            ..Settings::default()
        };
        let signed_out = Route::choose_with(&settings, &models, &client, || false);
        assert_eq!(signed_out.err(), Some(Blocked::NoLogin));
        let route = Route::choose_with(&settings, &models, &client, || true).expect("signed in");
        assert_eq!(route.mode(), Mode::Cloud);
        let sends = |settings: &Settings, login| route.sends_nearby_text(settings, || login);
        assert!(sends(&settings, Some(AuthMode::ChatGpt)));
        for login in [None, Some(AuthMode::ApiKey), Some(AuthMode::Unknown)] {
            assert!(!sends(&settings, login));
        }
        settings.cleanup_context = false;
        assert!(!sends(&settings, Some(AuthMode::ChatGpt)));
        settings.cleanup_context = true;
        settings.cleanup = false;
        assert!(!sends(&settings, Some(AuthMode::ChatGpt)));
    }

    #[test]
    fn the_tray_only_mentions_an_account_for_the_cloud() {
        let folder = Folder::new();
        let mut models = models(&folder);
        let mut settings = Settings::default();
        assert!(status(&settings, &models).is_some_and(|s| s.contains("Choose")));
        settings.model = "imported/Mine".into();
        assert!(status(&settings, &models).is_some_and(|s| s.contains("on this computer")));
        models.update(0, Update::Engine(None));
        assert!(status(&settings, &models).is_some_and(|s| s.contains("missing")));
        settings.mode = Mode::Cloud;
        assert_eq!(status(&settings, &models), None);
    }
}
