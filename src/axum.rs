use ::axum::Json;
use ::axum::extract::{FromRequest, Request};
use ::axum::http::StatusCode;
use ::axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::Validate;

pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(IntoResponse::into_response)?;
        value.validate().map_err(|errors| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "errors": errors
                        .into_iter()
                        .map(|error| json!({
                            "property": error.property,
                            "constraint": error.constraint,
                            "message": error.message,
                        }))
                        .collect::<Vec<_>>()
                })),
            )
                .into_response()
        })?;
        Ok(Self(value))
    }
}
