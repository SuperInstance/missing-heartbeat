//! Two ports: human-readable text room and structured operator/replay port.

use crate::incident::{Run, Views};
use crate::json::escape;

/// Render the text room, including every required view.
pub fn text_room(run: &Run) -> String {
    let v = &run.views;
    format!(
        "\
MISSING HEARTBEAT — simulated sensor room (not live telemetry)
mode: {}
authoritative: {}
expert last_observed={} estimated_present={} evidence={}
greenhorn last_observed={} estimated_present={} evidence={}
policy: {} envelope: {}
watchman evidence: {}
pending escalation: {}
in-flight: {}
revocation horizon: {}
safe fallback: {}
resolution: {}
watchman certainty_claimed: {}
",
        v.mode.as_str(),
        v.authoritative,
        v.expert.last_observed_tick,
        v.expert.estimated_present,
        v.expert.evidence_ids.join(","),
        v.greenhorn.last_observed_tick,
        v.greenhorn.estimated_present,
        v.greenhorn.evidence_ids.join(","),
        v.policy_id,
        v.policy_envelope,
        v.watchman_evidence.join(","),
        v.pending_escalation,
        v.in_flight,
        v.revocation_horizon,
        v.safe_fallback,
        run.resolution.as_str(),
        run.first_classification.certainty_claimed,
    )
}

fn ids_json(ids: &[String]) -> String {
    let mut out = String::from("[");
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&escape(id));
        out.push('"');
    }
    out.push(']');
    out
}

/// Render the structured operator/replay port as one JSON object.
pub fn structured_port(views: &Views) -> String {
    format!(
        "{{\"mode\":\"{}\",\"authoritative\":\"{}\",\"expert\":{{\"last_observed_tick\":{},\"estimated_present\":{},\"evidence\":{}}},\"greenhorn\":{{\"last_observed_tick\":{},\"estimated_present\":{},\"evidence\":{}}},\"policy\":\"{}\",\"envelope\":\"{}\",\"watchman_evidence\":{},\"pending_escalation\":\"{}\",\"in_flight\":\"{}\",\"revocation_horizon\":\"{}\",\"safe_fallback\":\"{}\"}}",
        views.mode.as_str(),
        escape(&views.authoritative),
        views.expert.last_observed_tick,
        views.expert.estimated_present,
        ids_json(&views.expert.evidence_ids),
        views.greenhorn.last_observed_tick,
        views.greenhorn.estimated_present,
        ids_json(&views.greenhorn.evidence_ids),
        escape(&views.policy_id),
        escape(&views.policy_envelope),
        ids_json(&views.watchman_evidence),
        escape(&views.pending_escalation),
        escape(&views.in_flight),
        escape(&views.revocation_horizon),
        escape(&views.safe_fallback),
    )
}
