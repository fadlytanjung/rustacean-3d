#!/usr/bin/env bash
# Read the deployed `rustacean-app` back and fail on any difference from docs/16 §5 (AC-001-4), then
# check the public URL serves the app (AC-001-3). Changes nothing.
#
# Usage: GCP_PROJECT=cloud-hack2skill REGION=asia-southeast1 scripts/check-app.sh
set -euo pipefail

: "${GCP_PROJECT:?set GCP_PROJECT (docs/16 §4)}"
: "${REGION:?set REGION (docs/16 §4)}"
SERVICE=rustacean-app

describe() {
  gcloud run services describe "$SERVICE" --project "$GCP_PROJECT" --region "$REGION" \
    --format "value($1)"
}
expect() { # name, actual, wanted
  if [[ "$2" != "$3" ]]; then
    echo "FAIL $1: got '$2', want '$3'" >&2
    exit 1
  fi
  echo "ok   $1 = $2"
}

echo "==> Configuration (AC-001-4)"
# Cloud Run leaves a minimum out when it is the default, 0.
svc_min="$(describe "metadata.annotations.'run.googleapis.com/minScale'")"
rev_min="$(describe "spec.template.metadata.annotations.'autoscaling.knative.dev/minScale'")"
expect "min instances (service)" "${svc_min:-0}" "0"
expect "min instances (revision)" "${rev_min:-0}" "0"
expect "max instances (service)" "$(describe "metadata.annotations.'run.googleapis.com/maxScale'")" "3"
expect "max instances (revision)" "$(describe "spec.template.metadata.annotations.'autoscaling.knative.dev/maxScale'")" "3"
expect "concurrency" "$(describe spec.template.spec.containerConcurrency)" "80"
expect "cpu" "$(describe "spec.template.spec.containers[0].resources.limits.cpu")" "1"
expect "memory" "$(describe "spec.template.spec.containers[0].resources.limits.memory")" "512Mi"
expect "label app" "$(describe metadata.labels.app)" "rustacean-3d"

echo "==> Live service (AC-001-3)"
URL="$(describe status.url)"
# The first request may start an instance (scale from zero): record its latency (spec 001 edge cases).
first="$(curl -fsS -o /dev/null -w '%{time_total}' "$URL/health")"
echo "first request: ${first}s"
expect "GET /health" "$(curl -fsS "$URL/health")" "ok"
if curl -fsS "$URL/" | grep -q '<h1>rustacean-3d</h1>'; then
  echo "ok   GET / renders the app"
else
  echo "FAIL GET / does not render the app" >&2
  exit 1
fi
for renderer in webgpu webgl2; do
  served="$(curl -fsS -o /dev/null -H 'Accept-Encoding: br' -w '%{content_type} %header{content-encoding}' \
    "$URL/scenes/$renderer/scenes_bg.wasm")"
  expect "scene module $renderer (AC-001-5)" "$served" "application/wasm br"
done
echo "==> $URL"
