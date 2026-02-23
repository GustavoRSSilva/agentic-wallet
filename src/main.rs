use std::{collections::HashMap, sync::Arc};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing::info;
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    wallets: Arc<RwLock<HashMap<String, Wallet>>>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct HealthResponse {
    status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct CreateWalletRequest {
    name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Wallet {
    id: String,
    name: String,
    #[schema(example = "0x3ab24de29de79f96f1cfab8b0972f7a1f5711138")]
    address: String,
    status: WalletStatus,
    #[schema(example = "2026-02-19T18:20:00Z")]
    created_at: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum WalletStatus {
    Active,
    Paused,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ErrorBody {
    error: ApiError,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ApiError {
    code: String,
    message: String,
    request_id: String,
}

#[derive(OpenApi)]
#[openapi(
    paths(health, create_wallet, get_wallet, list_wallets, pause_wallet, unpause_wallet),
    components(
        schemas(
            HealthResponse,
            CreateWalletRequest,
            Wallet,
            WalletStatus,
            ErrorBody,
            ApiError
        )
    ),
    tags(
        (name = "health", description = "Service health endpoints"),
        (name = "wallets", description = "Shared wallet endpoints")
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "agentic_wallet=debug,tower_http=debug".to_string()),
        )
        .init();

    let state = AppState {
        wallets: Arc::new(RwLock::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/wallets", post(create_wallet).get(list_wallets))
        .route("/v1/wallets/{wallet_id}", get(get_wallet))
        .route("/v1/wallets/{wallet_id}/pause", post(pause_wallet))
        .route("/v1/wallets/{wallet_id}/unpause", post(unpause_wallet))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("binding server address should succeed");

    info!("server listening on http://localhost:3000");
    axum::serve(listener, app).await.expect("server should run");
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse)
    )
)]
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}

#[utoipa::path(
    post,
    path = "/v1/wallets",
    tag = "wallets",
    request_body = CreateWalletRequest,
    responses(
        (status = 201, description = "Wallet created", body = Wallet),
        (status = 400, description = "Invalid input", body = ErrorBody),
        (status = 409, description = "Wallet name already exists", body = ErrorBody)
    )
)]
async fn create_wallet(
    State(state): State<AppState>,
    Json(payload): Json<CreateWalletRequest>,
) -> Result<(StatusCode, Json<Wallet>), (StatusCode, Json<ErrorBody>)> {
    let normalized_name = normalize_wallet_name(&payload.name);
    if normalized_name.is_empty() {
        return Err(bad_request(
            "VALIDATION_ERROR",
            "Wallet name cannot be empty",
        ));
    }

    let mut wallets = state.wallets.write().await;
    if wallets
        .values()
        .any(|wallet| normalize_wallet_name(&wallet.name) == normalized_name)
    {
        return Err(conflict(
            "CONFLICT",
            "Wallet name already exists. Names must be unique.",
        ));
    }

    let address = derive_wallet_address(&normalized_name);
    let wallet = Wallet {
        id: format!("wal_{}", Uuid::new_v4().simple()),
        name: normalized_name,
        address,
        status: WalletStatus::Active,
        created_at: Utc::now().to_rfc3339(),
    };

    wallets.insert(wallet.id.clone(), wallet.clone());

    Ok((StatusCode::CREATED, Json(wallet)))
}

#[utoipa::path(
    get,
    path = "/v1/wallets",
    tag = "wallets",
    responses(
        (status = 200, description = "Wallet list", body = [Wallet])
    )
)]
async fn list_wallets(State(state): State<AppState>) -> Json<Vec<Wallet>> {
    let wallets = state.wallets.read().await;
    Json(wallets.values().cloned().collect())
}

#[utoipa::path(
    get,
    path = "/v1/wallets/{wallet_id}",
    tag = "wallets",
    params(
        ("wallet_id" = String, Path, description = "Wallet ID")
    ),
    responses(
        (status = 200, description = "Wallet", body = Wallet),
        (status = 404, description = "Wallet not found", body = ErrorBody)
    )
)]
async fn get_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<String>,
) -> Result<Json<Wallet>, (StatusCode, Json<ErrorBody>)> {
    let wallets = state.wallets.read().await;
    let wallet = wallets
        .get(&wallet_id)
        .cloned()
        .ok_or_else(|| not_found("NOT_FOUND", "Wallet not found"))?;
    Ok(Json(wallet))
}

#[utoipa::path(
    post,
    path = "/v1/wallets/{wallet_id}/pause",
    tag = "wallets",
    params(
        ("wallet_id" = String, Path, description = "Wallet ID")
    ),
    responses(
        (status = 200, description = "Wallet paused", body = Wallet),
        (status = 404, description = "Wallet not found", body = ErrorBody)
    )
)]
async fn pause_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<String>,
) -> Result<Json<Wallet>, (StatusCode, Json<ErrorBody>)> {
    update_wallet_status(state, wallet_id, WalletStatus::Paused).await
}

#[utoipa::path(
    post,
    path = "/v1/wallets/{wallet_id}/unpause",
    tag = "wallets",
    params(
        ("wallet_id" = String, Path, description = "Wallet ID")
    ),
    responses(
        (status = 200, description = "Wallet unpaused", body = Wallet),
        (status = 404, description = "Wallet not found", body = ErrorBody)
    )
)]
async fn unpause_wallet(
    State(state): State<AppState>,
    Path(wallet_id): Path<String>,
) -> Result<Json<Wallet>, (StatusCode, Json<ErrorBody>)> {
    update_wallet_status(state, wallet_id, WalletStatus::Active).await
}

async fn update_wallet_status(
    state: AppState,
    wallet_id: String,
    status: WalletStatus,
) -> Result<Json<Wallet>, (StatusCode, Json<ErrorBody>)> {
    let mut wallets = state.wallets.write().await;
    let wallet = wallets
        .get_mut(&wallet_id)
        .ok_or_else(|| not_found("NOT_FOUND", "Wallet not found"))?;
    wallet.status = status;
    Ok(Json(wallet.clone()))
}

fn bad_request(code: &str, message: &str) -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::BAD_REQUEST,
        Json(ErrorBody {
            error: ApiError {
                code: code.to_string(),
                message: message.to_string(),
                request_id: format!("req_{}", Uuid::new_v4().simple()),
            },
        }),
    )
}

fn not_found(code: &str, message: &str) -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorBody {
            error: ApiError {
                code: code.to_string(),
                message: message.to_string(),
                request_id: format!("req_{}", Uuid::new_v4().simple()),
            },
        }),
    )
}

fn conflict(code: &str, message: &str) -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::CONFLICT,
        Json(ErrorBody {
            error: ApiError {
                code: code.to_string(),
                message: message.to_string(),
                request_id: format!("req_{}", Uuid::new_v4().simple()),
            },
        }),
    )
}

fn normalize_wallet_name(name: &str) -> String {
    name.trim().to_string()
}

fn derive_wallet_address(wallet_name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(wallet_name.as_bytes());
    let digest = hasher.finalize();

    let mut hex = String::with_capacity(40);
    for byte in digest.iter().take(20) {
        hex.push_str(&format!("{byte:02x}"));
    }
    format!("0x{hex}")
}
