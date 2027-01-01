//! Mountable SSE streams owned by the transport.
use crate::manifest::{Result, Schemas, Seat};
use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::get,
    Router,
};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Clone)]
pub struct Events {
    seat: Seat,
}
impl Events {
    pub fn new(schemas: &Schemas) -> Result<Self> {
        let this = Self {
            seat: schemas.events.clone(),
        };
        this.open_value("startup")?;
        Ok(this)
    }
    pub fn router(&self) -> Router {
        Router::new()
            .route("/events", get(open))
            .with_state(self.clone())
    }
    fn open_value(&self, id: &str) -> Result<Value> {
        let value = json!({
            "schema": self.seat.id(),
            "streamId": id,
        });
        self.seat.validate(&value, Some("open"))?;
        Ok(value)
    }
}
async fn open(State(events): State<Events>) -> Response {
    let id = uuid::Uuid::new_v4().to_string();
    let opened = match events.open_value(&id) {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let (sender, mut receiver) = mpsc::channel::<Event>(1);
    tokio::spawn(async move {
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
