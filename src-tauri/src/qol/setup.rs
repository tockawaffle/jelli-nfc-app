use serde::{Deserialize, Serialize};
use std::sync::{atomic::AtomicBool, Arc};
use tauri::{AppHandle, Emitter};

use crate::{
    qol::state_manager::{self},
    readers::acr122u::{commands::connect, utils::errors::ReaderError},
};
use std::sync::atomic::Ordering;

#[derive(Serialize, Deserialize, Clone)]
pub(crate) enum SetupSteps {
    /// Setup started, made to sync with the UI
    SetupStarted,
    /// Checks if the reader is connected and supported
    CheckIfReaderIsConnectedAndSupported,
    /// Checks if there is a user logged in the web app via the API by using the API key stored in the app
    CheckUserIsAuthenticated,
    /// Checks if the user has access to the app by sending a request to the web app
    CheckIfUserHasAccessToTheApp,
    /// Checks if the app is connected to the web app
    ConnectToWebApp,
    /// Complete the setup
    Complete,
}

impl SetupSteps {
    pub(crate) fn create_title(&self) -> String {
        match self {
            SetupSteps::SetupStarted => "Setup Started".to_string(),
            SetupSteps::CheckIfReaderIsConnectedAndSupported => "Verifying Reader".to_string(),
            SetupSteps::CheckUserIsAuthenticated => "User Authentication".to_string(),
            SetupSteps::CheckIfUserHasAccessToTheApp => "User Access Verification".to_string(),
            SetupSteps::ConnectToWebApp => "Connecting to Web App".to_string(),
            SetupSteps::Complete => "Setup Complete".to_string(),
        }
    }

    pub(crate) fn create_description(&self) -> String {
        match self {
            SetupSteps::SetupStarted => "Setup has started".to_string(),
            SetupSteps::CheckIfReaderIsConnectedAndSupported => {
                "Verifying if the reader is connected and supported. If the reader is not connected, the app will not work.".to_string()
            }
            SetupSteps::CheckUserIsAuthenticated => {
                "Verifying if the user is authenticated. If the user is not authenticated, the app will not work.".to_string()	
            }
            SetupSteps::CheckIfUserHasAccessToTheApp => {
                "Verifying if the user has access to the app. If the user does not have access, the app will not work.".to_string()
            }
            SetupSteps::ConnectToWebApp => {
                "Connecting to the web app. If the connection is not successful, the app will not work.".to_string()
            }
            SetupSteps::Complete => "Setup complete. The app is now ready to use.".to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub(crate) enum SetupStepResult {
    Reader { reader: String },
    ApiKey { api_key: String },
    None,
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) enum SetupStepError {
    Error(String),
    Json(serde_json::Value),
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct SetupStep {
    pub(crate) step: SetupSteps,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) is_running: bool,
    pub(crate) is_failed: bool,
    pub(crate) is_completed: bool,
    pub(crate) error: Option<SetupStepError>,
    pub(crate) result: SetupStepResult,
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct AuthenticationState {
    pub(crate) api_key: String,
    pub(crate) url: String,
    pub(crate) is_authenticated: Arc<AtomicBool>,
    pub(crate) is_access_granted: Arc<AtomicBool>,
    pub(crate) is_connected: Arc<AtomicBool>,
    pub(crate) error: Option<SetupStepError>,
}

impl Default for AuthenticationState {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            url: String::new(),
            is_authenticated: Arc::new(AtomicBool::new(false)),
            is_access_granted: Arc::new(AtomicBool::new(false)),
            is_connected: Arc::new(AtomicBool::new(false)),
            error: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct SetupState {
    pub(crate) app_status: Vec<SetupStep>,
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            app_status: Vec::new(),
        }
    }
}

fn reader_status() -> Result<SetupStep, SetupStep> {
    match connect() {
        Ok(reader) => {
            log::info!("[Jelli NFC] Reader connected successfully");
            Ok(SetupStep {
                step: SetupSteps::CheckIfReaderIsConnectedAndSupported,
                title: SetupSteps::CheckIfReaderIsConnectedAndSupported.create_title(),
                description: SetupSteps::CheckIfReaderIsConnectedAndSupported.create_description(),
                is_running: false,
                is_completed: true,
                is_failed: false,
                error: None,
                result: SetupStepResult::Reader {
                    reader: reader.reader.clone().to_string(),
                },
            })
        }
        Err(e) => {
            let error: ReaderError = e.into();

            log::info!("[Jelli NFC] Error connecting to the reader: {}", error);
            Err(SetupStep {
                step: SetupSteps::CheckIfReaderIsConnectedAndSupported,
                title: SetupSteps::CheckIfReaderIsConnectedAndSupported.create_title(),
                description: SetupSteps::CheckIfReaderIsConnectedAndSupported.create_description(),
                is_running: false,
                is_completed: false,
                is_failed: true,
                error: Some(SetupStepError::Error(error.to_string().clone())),
                result: SetupStepResult::None,
            })
        }
    }
}

fn setup_step(mut current_steps: Vec<SetupStep>, new_step: SetupStep) -> Vec<SetupStep> {
    current_steps.push(new_step.clone());
    current_steps
}

#[tauri::command]
pub(crate) async fn setup(app: AppHandle) -> Result<Vec<SetupStep>, SetupStep> {
    let mut steps: Vec<SetupStep> = Vec::new();

    // Emit initial SetupStarted step for the UI
    state_manager::access::with_write::<SetupState, _, _>(&app, |state| {
        state.app_status = steps.clone();
    });
    app.emit_to(
        "main",
        "setup_step_completed",
        SetupStep {
            step: SetupSteps::SetupStarted,
            title: SetupSteps::SetupStarted.create_title(),
            description: SetupSteps::SetupStarted.create_description(),
            is_running: false,
            is_completed: true,
            is_failed: false,
            error: None,
            result: SetupStepResult::None,
        },
    )
    .unwrap();

    // First we check if the reader is connected and supported
    log::info!("[Jelli NFC] Checking if the reader is connected and supported...");
    match reader_status() {
        Ok(reader_step) => {
            log::info!("[Jelli NFC] Reader connected successfully");
            steps = setup_step(steps, reader_step.clone());

            state_manager::access::with_write::<SetupState, _, _>(&app, |state| {
                state.app_status = steps.clone();
            });
            app.emit_to("main", "setup_step_completed", reader_step.clone())
                .unwrap();
        }
        Err(reader_step) => {
            steps = setup_step(steps, reader_step.clone());

            state_manager::access::with_write::<SetupState, _, _>(&app, |state| {
                state.app_status = steps.clone();
            });
            app.emit_to("main", "setup_step_failed", reader_step.clone())
                .unwrap();

            return Err(reader_step);
        }
    }

    // Then we check if the user is authenticated
    log::info!("[Jelli NFC] Checking if the user is authenticated...");
    match check_user_is_authenticated(app.clone()).await {
        Ok(user_step) => {
            steps = setup_step(steps, user_step.clone());

            state_manager::access::with_write::<SetupState, _, _>(&app, |state| {
                state.app_status = steps.clone();
            });
            app.emit_to("main", "setup_step_completed", user_step.clone())
                .unwrap();
        }
        Err(user_step) => {
            steps = setup_step(steps, user_step.clone());

            state_manager::access::with_write::<SetupState, _, _>(&app, |state| {
                state.app_status = steps.clone();
            });
            app.emit_to("main", "setup_step_failed", user_step.clone())
                .unwrap();

            return Err(user_step);
        }
    }

    Ok(steps)
}

#[tauri::command]
pub(crate) async fn check_user_is_authenticated(app: AppHandle) -> Result<SetupStep, SetupStep> {
    // First we check if the user is authenticated
    log::info!("[Jelli NFC] Checking if the user is authenticated...");

    match keyring::Entry::new("jelli-nfc", "api-key") {
        Ok(api_key) => match api_key.get_password() {
            Ok(api_key) => {
                log::info!("[Jelli NFC] API key found");
                state_manager::access::with_write::<AuthenticationState, _, _>(&app, |state| {
                    state.api_key = api_key.clone();
                    state.is_authenticated.store(true, Ordering::SeqCst);
                    state.error = None;
                });
                Ok(SetupStep {
                    step: SetupSteps::CheckUserIsAuthenticated,
                    title: SetupSteps::CheckUserIsAuthenticated.create_title(),
                    description: SetupSteps::CheckUserIsAuthenticated.create_description(),
                    is_running: false,
                    is_completed: true,
                    is_failed: false,
                    error: None,
                    result: SetupStepResult::ApiKey {
                        api_key: api_key.to_string().clone(),
                    },
                })
            }
            Err(e) => {
                log::info!(
                    "[Jelli NFC] Error getting the API key: {}",
                    e.to_string().clone()
                );
                state_manager::access::with_write::<AuthenticationState, _, _>(&app, |state| {
                    state.is_authenticated.store(false, Ordering::SeqCst);
                    state.error = Some(SetupStepError::Error(e.to_string().clone()));
                });
                Err(SetupStep {
                    step: SetupSteps::CheckUserIsAuthenticated,
                    title: SetupSteps::CheckUserIsAuthenticated.create_title(),
                    description: SetupSteps::CheckUserIsAuthenticated.create_description(),
                    is_running: false,
                    is_completed: false,
                    is_failed: true,
                    error: Some(SetupStepError::Error(e.to_string().clone())),
                    result: SetupStepResult::None,
                })
            }
        },
        Err(e) => {
            log::info!(
                "[Jelli NFC] Error getting the API key: {}",
                e.to_string().clone()
            );
            state_manager::access::with_write::<AuthenticationState, _, _>(&app, |state| {
                state.is_authenticated.store(false, Ordering::SeqCst);
                state.error = Some(SetupStepError::Error(e.to_string().clone()));
            });
            return Err(SetupStep {
                step: SetupSteps::CheckUserIsAuthenticated,
                title: SetupSteps::CheckUserIsAuthenticated.create_title(),
                description: SetupSteps::CheckUserIsAuthenticated.create_description(),
                is_running: false,
                is_completed: false,
                is_failed: true,
                error: Some(SetupStepError::Error(e.to_string().clone())),
                result: SetupStepResult::None,
            });
        }
    }
}

#[tauri::command]
pub(crate) async fn save_credentials(
    app: AppHandle,
    api_key: String,
    url: String,
) -> Result<(), String> {
    // Persist API key into the OS keyring
    match keyring::Entry::new("jelli-nfc", "api-key") {
        Ok(entry) => {
            if let Err(e) = entry.set_password(&api_key) {
                return Err(e.to_string());
            }
        }
        Err(e) => return Err(e.to_string()),
    }

    // Update in-memory authentication state for immediate UI feedback
    state_manager::access::with_write::<AuthenticationState, _, _>(&app, |state| {
        state.api_key = api_key.clone();
        state.url = url.clone();
        state.error = None;
        state.is_authenticated.store(true, Ordering::SeqCst);
    });

    Ok(())
}
