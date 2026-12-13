// The simulator calls on_event for each simulated event.
fn on_event(event_type, time_ms) {
    if event_type == "clock.advanced" {
        "Heartbeat at " + time_ms + " ms"
    } else {
        "Ignored " + event_type
    }
}
