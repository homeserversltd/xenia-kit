//! Mountable SSE streams owned by the transport.
use crate::manifest::{Result, Schemas, Seat};
use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::mpsc;

#[derive(Clone)]
pub struct Events {
    inner: Arc<Inner>,
}
struct Inner {
    seat: Seat,
    renew_route: String,
    active: Mutex<HashSet<String>>,
}
struct Cleanup {
    inner: Arc<Inner>,
    id: String,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        self.inner
            .active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.id);
    }
}
impl Events {
    /// `renew_route` is the legacy browser-facing crown proxy route, not the local mount.
    pub fn new(schemas: &Schemas, renew_route: impl Into<String>) -> Result<Self> {
        let renew_route = renew_route.into();
        if !renew_route.starts_with('/')
            || renew_route.starts_with("//")
            || renew_route.contains(['\r', '\n', '?', '#'])
        {
            return Err("renew route must be a same-origin absolute path".into());
        }
        let this = Self {
            inner: Arc::new(Inner {
                seat: schemas.events.clone(),
                renew_route,
                active: Mutex::new(HashSet::new()),
            }),
        };
        this.open_value("startup")?;
        Ok(this)
    }
    pub fn router(&self) -> Router {
        Router::new()
            .route("/events", get(open))
            .route("/events/renew", post(renew))
            .with_state(self.clone())
    }
    fn open_value(&self, id: &str) -> Result<Value> {
        // The v1 open form still requires lease metadata; it no longer controls lifetime.
        let value = json!({
            "schema": self.inner.seat.id(),
            "streamId": id,
            "leaseSeconds": 30,
            "renewRoute": self.inner.renew_route,
        });
        self.inner.seat.validate(&value, Some("open"))?;
        Ok(value)
    }
    /// Number of open streams, kept under the legacy method name for callers.
    pub fn active_leases(&self) -> usize {
        self.inner
            .active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .len()
    }
}
async fn open(State(events): State<Events>) -> Response {
    let id = uuid::Uuid::new_v4().to_string();
    let opened = match events.open_value(&id) {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let (sender, mut receiver) = mpsc::channel::<Event>(1);
    events
        .inner
        .active
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.clone());
    let cleanup = Cleanup {
        inner: events.inner,
        id,
    };
    // Capture the guard before the task's first poll so cancellation also cleans up.
    tokio::spawn(async move {
        let _cleanup = cleanup;
        let event = Event::default()
            .event("pulse.open")
            .data(opened.to_string());
        if sender.send(event).await.is_ok() {
            sender.closed().await;
        }
    });
    let stream = async_stream::stream! {
        while let Some(event) = receiver.recv().await {
            yield Ok::<Event, std::convert::Infallible>(event);
        }
    };
    let sse = Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(10))
            .text("pulse.keepalive"),
    );
    (
        [("x-accel-buffering", "no")],
        [(header::CACHE_CONTROL, "no-cache")],
        sse,
    )
        .into_response()
}
async fn renew() -> StatusCode {
    StatusCode::OK
}
