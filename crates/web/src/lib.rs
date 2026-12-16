pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/state", get(state_get))
        .route("/api/stream", get(stream))      // SSE: ecos, relojes, ecos de ausentes
        .route("/api/act", post(act))
        .route("/api/author/:op", post(author))
        .fallback_service(ServeDir::new("static").fallback(ServeFile::new("static/index.html")))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn stream(State(s): State<AppState>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = s.bus.subscribe();
    Sse::new(UnboundedReceiverStream::new(rx).map(|e| Ok(Event::default().json_data(e).unwrap())))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}
