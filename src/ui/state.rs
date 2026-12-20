use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use iced::widget::image::Handle;
use iced::Command;

use crate::config::{LaunchySettings, Paths};
use crate::domain::GameState;
use crate::download::filename::game_url;
use crate::download::{DownloadManager, DownloadRequest, DownloadedFile};
use crate::error::{LaunchyError, Result};
use crate::gamecheck::session::{CheckSession, CheckStatus, SessionStore};
use crate::library::{GameCollection, GameFilter, LibraryService};
use crate::platform::paths::parent_dir;
use crate::platform::{launch_direct, open_path, pick_directory, pick_file, GameCheckHandle};
use crate::storage::{GameRepository, SettingsRepository};
use crate::ui::components::games::{DownloadFormState, GameFormState};
use crate::ui::messages::{Message, Page, PickTarget, StatusKind, StatusMessage};
use crate::ui::pages::OnboardingState;
use crate::util::strings::is_blank;

#[derive(Debug, Clone)]
pub struct Wallpaper {
    pub handle: Handle,
    pub source: String,
}

pub struct AppState {
    pub settings: LaunchySettings,
    pub paths: Paths,
    pub collection: GameCollection,
    pub service: LibraryService,
    pub page: Page,
    pub onboarding: OnboardingState,
    pub game_form: GameFormState,
    pub download_form: DownloadFormState,
    pub filter: GameFilter,
    pub sessions: Vec<CheckSession>,
    pub status: Option<StatusMessage>,
    pub wallpaper: Option<Wallpaper>,
    pub active_checks: HashMap<String, GameCheckHandle>,
}

impl AppState {
    pub fn load() -> Self {
        let paths = Paths::discover();
        let _ = paths.ensure();
        let settings = SettingsRepository::new(paths.settings_file())
            .load()
            .unwrap_or_default();
        let service = LibraryService::new(GameRepository::new(paths.games_file()));
        let collection = service.load().unwrap_or_default();
        let page = if settings.onboarding_completed {
            Page::Library
        } else {
            Page::Onboarding
        };
        let onboarding = OnboardingState::from_settings(&settings);
        let wallpaper = settings
            .wallpaper_path
            .as_deref()
            .and_then(|path| read_wallpaper(path).ok());
        let sessions = SessionStore::new(paths.sessions_dir.clone())
            .load_all()
            .unwrap_or_default();
        Self {
            settings,
            paths,
            collection,
            service,
            page,
            onboarding,
            game_form: GameFormState::default(),
            download_form: DownloadFormState::default(),
            filter: GameFilter::default(),
            sessions,
            status: None,
            wallpaper,
            active_checks: HashMap::new(),
        }
    }

    pub fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::Navigate(page) => self.page = page,
            Message::Poll => self.refresh(),
            Message::DismissStatus => self.status = None,
            Message::PickPath(target) => {
                return Command::perform(async move { pick(target).await }, move |result| {
                    Message::PickerFinished(target, result)
                })
            }
            Message::PickerFinished(target, result) => self.picker_finished(target, result),
            Message::OnboardingBuiltinWallpaperChanged(value) => {
                self.onboarding.builtin_wallpaper = value
            }
            Message::OnboardingSubmit => self.complete_onboarding(),
            Message::GameQueryChanged(value) => self.filter.query = value,
            Message::GameTitleChanged(value) => self.game_form.title = value,
            Message::AddGame => self.add_game(),
            Message::SelectGame(id) => self.page = Page::Details(id),
            Message::LaunchGame(id) => self.launch_game(&id),
            Message::RemoveGame(id) => self.remove_game(&id),
            Message::OpenGameFolder(id) => self.open_game_folder(&id),
            Message::DownloadGameIdChanged(value) => self.download_form.game_id = value,
            Message::DownloadTitleChanged(value) => self.download_form.title = value,
            Message::DownloadUrlChanged(value) => self.download_form.url = value,
            Message::DownloadSubmit => return self.submit_download(),
            Message::DownloadFinished(result) => self.download_finished(result),
            Message::SettingsBuiltinWallpaperChanged(value) => {
                self.settings.builtin_wallpaper = value
            }
            Message::SettingsGamecheckToggled(value) => self.settings.gamecheck_enabled = value,
            Message::SaveSettings => self.save_settings(),
            Message::LoadWallpaper => self.load_settings_wallpaper(),
            Message::ClearWallpaper => {
                self.settings.wallpaper_path = None;
                self.wallpaper = None;
                self.save_settings();
            }
        }
        Command::none()
    }

    fn picker_finished(
        &mut self,
        target: PickTarget,
        result: std::result::Result<Option<String>, String>,
    ) {
        let path = match result {
            Ok(Some(path)) => path,
            Ok(None) => return,
            Err(error) => {
                self.set_status(StatusKind::Error, error);
                return;
            }
        };
        match target {
            PickTarget::Executable => {
                if is_blank(&self.game_form.title) {
                    self.game_form.title = Path::new(&path)
                        .file_stem()
                        .and_then(|name| name.to_str())
                        .unwrap_or("Mon jeu")
                        .to_string();
                }
                self.game_form.executable_path = path;
            }
            PickTarget::Library => {
                self.onboarding.library_dir = path.clone();
                self.settings.library_dir = path;
            }
            PickTarget::Downloads => {
                self.onboarding.downloads_dir = path.clone();
                self.settings.downloads_dir = path;
            }
            PickTarget::Wallpaper => {
                self.onboarding.wallpaper_path = path.clone();
                self.settings.wallpaper_path = Some(path.clone());
                match read_wallpaper(&path) {
                    Ok(wallpaper) => self.wallpaper = Some(wallpaper),
                    Err(error) => {
                        self.set_status(StatusKind::Warning, error.to_string());
                        return;
                    }
                }
            }
        }
        self.set_status(StatusKind::Success, "Chemin sélectionné".to_string());
    }

    fn complete_onboarding(&mut self) {
        self.settings.library_dir = self.onboarding.library_dir.clone();
        self.settings.downloads_dir = self.onboarding.downloads_dir.clone();
        self.settings.builtin_wallpaper = self.onboarding.builtin_wallpaper.clone();
        self.settings.wallpaper_path = if is_blank(&self.onboarding.wallpaper_path) {
            None
        } else {
            Some(self.onboarding.wallpaper_path.clone())
        };
        self.settings.onboarding_completed = true;
        if let Err(error) = self.persist_settings() {
            self.set_status(StatusKind::Error, error.to_string());
            return;
        }
        if let Some(path) = self.settings.wallpaper_path.clone() {
            match read_wallpaper(&path) {
                Ok(wallpaper) => self.wallpaper = Some(wallpaper),
                Err(error) => self.set_status(StatusKind::Warning, error.to_string()),
            }
        }
        self.page = Page::Library;
        self.set_status(StatusKind::Success, "Launchy est prêt".to_string());
    }

    fn add_game(&mut self) {
        let title = self.game_form.title.trim().to_string();
        let executable = self.game_form.executable_path.trim().to_string();
        match self.service.add(title, executable) {
            Ok(game) => {
                self.collection.upsert(game);
                self.game_form = GameFormState::default();
                self.set_status(StatusKind::Success, "Jeu ajouté".to_string());
            }
            Err(error) => self.set_status(StatusKind::Error, error.to_string()),
        }
    }

    fn remove_game(&mut self, id: &str) {
        self.active_checks.remove(id);
        match self.service.remove(id) {
            Ok(collection) => {
                self.collection = collection;
                if matches!(&self.page, Page::Details(selected) if selected == id) {
                    self.page = Page::Library;
                }
                self.set_status(StatusKind::Success, "Jeu supprimé".to_string());
            }
            Err(error) => self.set_status(StatusKind::Error, error.to_string()),
        }
    }

    fn launch_game(&mut self, id: &str) {
        let Some(game) = self.collection.get(id).cloned() else {
            self.set_status(StatusKind::Error, "Jeu introuvable".to_string());
            return;
        };
        if !self.settings.gamecheck_enabled {
            return match launch_direct(&game) {
                Ok(()) => {
                    self.set_status(StatusKind::Success, "Jeu lancé sans GameCheck™".to_string())
                }
                Err(error) => self.set_status(StatusKind::Error, error.to_string()),
            };
        }
        match GameCheckHandle::start(&game, self.paths.sessions_dir.clone()) {
            Ok(handle) => {
                self.active_checks.insert(id.to_string(), handle);
                if let Some(game) = self.collection.get_mut(id) {
                    game.mark_running();
                    let _ = self.service.save(&self.collection);
                }
                self.set_status(StatusKind::Success, "GameCheck™ a démarré".to_string());
            }
            Err(error) => self.set_status(StatusKind::Error, error.to_string()),
        }
    }

    fn open_game_folder(&mut self, id: &str) {
        let Some(game) = self.collection.get(id) else {
            self.set_status(StatusKind::Error, "Jeu introuvable".to_string());
            return;
        };
        let directory = game
            .install_dir
            .clone()
            .or_else(|| parent_dir(&game.executable_path));
        match directory {
            Some(directory) => match open_path(&directory) {
                Ok(()) => self.set_status(StatusKind::Success, "Dossier ouvert".to_string()),
                Err(error) => self.set_status(StatusKind::Error, error.to_string()),
            },
            None => self.set_status(StatusKind::Warning, "Dossier introuvable".to_string()),
        }
    }

    fn submit_download(&mut self) -> Command<Message> {
        let id = self.download_form.game_id.trim().to_string();
        if is_blank(&id) {
            self.set_status(StatusKind::Error, "Identifiant du jeu requis".to_string());
            return Command::none();
        }
        let title = if is_blank(&self.download_form.title) {
            self.collection
                .get(&id)
                .map(|game| game.title.clone())
                .unwrap_or_else(|| id.clone())
        } else {
            self.download_form.title.trim().to_string()
        };
        let url = if self.download_form.url.trim().is_empty()
            || self.download_form.url.trim() == "https://games.launchy.vynora.fr/game/"
        {
            game_url(&id)
        } else {
            self.download_form.url.trim().to_string()
        };
        let request = DownloadRequest {
            game_id: id,
            title,
            url,
            destination_dir: PathBuf::from(&self.settings.downloads_dir),
        };
        self.set_status(StatusKind::Info, "Téléchargement en cours".to_string());
        Command::perform(
            async move { download(request).await },
            Message::DownloadFinished,
        )
    }

    fn download_finished(&mut self, result: std::result::Result<DownloadedFile, String>) {
        match result {
            Ok(file) => self.set_status(
                StatusKind::Success,
                format!("Fichier téléchargé : {}", file.path.display()),
            ),
            Err(error) => self.set_status(StatusKind::Error, error),
        }
    }

    fn save_settings(&mut self) {
        match self.persist_settings() {
            Ok(()) => self.set_status(StatusKind::Success, "Réglages enregistrés".to_string()),
            Err(error) => self.set_status(StatusKind::Error, error.to_string()),
        }
    }

    fn persist_settings(&self) -> Result<()> {
        self.settings.validate()?;
        fs::create_dir_all(&self.settings.library_dir)?;
        fs::create_dir_all(&self.settings.downloads_dir)?;
        SettingsRepository::new(self.paths.settings_file()).save(&self.settings)
    }

    fn load_settings_wallpaper(&mut self) {
        let Some(path) = self.settings.wallpaper_path.clone() else {
            self.set_status(
                StatusKind::Warning,
                "Choisis d’abord un fichier image".to_string(),
            );
            return;
        };
        match read_wallpaper(&path) {
            Ok(wallpaper) => {
                self.wallpaper = Some(wallpaper);
                self.set_status(StatusKind::Success, "Wallpaper chargé".to_string());
            }
            Err(error) => self.set_status(StatusKind::Error, error.to_string()),
        }
    }

    fn refresh(&mut self) {
        let finished: Vec<String> = self
            .active_checks
            .iter()
            .filter_map(|(id, handle)| {
                handle
                    .session()
                    .ok()
                    .flatten()
                    .and_then(|session| match session.status {
                        CheckStatus::Stopped | CheckStatus::Failed => Some(id.clone()),
                        _ => None,
                    })
            })
            .collect();
        for id in finished {
            self.active_checks.remove(&id);
        }
        let sessions = match SessionStore::new(self.paths.sessions_dir.clone()).load_all() {
            Ok(sessions) => sessions,
            Err(error) => {
                self.set_status(StatusKind::Error, error.to_string());
                return;
            }
        };
        let mut changed = false;
        for session in &sessions {
            let Some(game) = self.collection.get_mut(&session.game_id) else {
                continue;
            };
            let state = match session.status {
                CheckStatus::Starting | CheckStatus::Running | CheckStatus::Stopping => {
                    GameState::Running
                }
                CheckStatus::Stopped => GameState::Stopped,
                CheckStatus::Failed => GameState::Error,
            };
            if game.state != state {
                match state {
                    GameState::Running => game.mark_running(),
                    GameState::Stopped => game.mark_stopped(),
                    GameState::Error => game.mark_error(),
                    _ => game.touch(),
                }
                changed = true;
            }
        }
        if changed {
            let _ = self.service.save(&self.collection);
        }
        self.sessions = sessions;
    }

    fn set_status(&mut self, kind: StatusKind, message: String) {
        self.status = Some(StatusMessage::new(kind, message));
    }
}

async fn download(request: DownloadRequest) -> std::result::Result<DownloadedFile, String> {
    DownloadManager::new()
        .download(&request)
        .map_err(|error| error.to_string())
}

async fn pick(target: PickTarget) -> std::result::Result<Option<String>, String> {
    let result = match target {
        PickTarget::Executable => pick_file("Choisir un exécutable"),
        PickTarget::Library => pick_directory("Choisir la bibliothèque"),
        PickTarget::Downloads => pick_directory("Choisir les téléchargements"),
        PickTarget::Wallpaper => pick_file("Choisir un wallpaper"),
    };
    result.map_err(|error| error.to_string())
}

fn read_wallpaper(path: &str) -> Result<Wallpaper> {
    let path = Path::new(path);
    let supported = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg"
            )
        })
        .unwrap_or(false);
    if !supported {
        return Err(LaunchyError::InvalidInput(
            "Wallpaper must be a PNG or JPEG image".to_string(),
        ));
    }
    let bytes = fs::read(path)?;
    Ok(Wallpaper {
        handle: Handle::from_memory(bytes),
        source: path.to_string_lossy().to_string(),
    })
}
