#!/usr/bin/env bash
# Build the `app` image for linux/amd64 with Cloud Build, deploy it to Cloud Run with the cost caps
# from docs/16 §5, then check the live service (AC-001-3, AC-001-4).
#
# Usage: GCP_PROJECT=cloud-hack2skill REGION=asia-southeast1 scripts/deploy-app.sh
# Optional: BUILD_MACHINE (Cloud Build machine type, default e2-standard-2: cheapest, slow).
set -euo pipefail

: "${GCP_PROJECT:?set GCP_PROJECT (docs/16 §4)}"
: "${REGION:?set REGION (docs/16 §4)}"
BUILD_MACHINE="${BUILD_MACHINE:-e2-standard-2}"

SERVICE=rustacean-app
cd "$(git rev-parse --show-toplevel)"

# The image tag is the commit, so the tree must match it.
if [[ -n "$(git status --porcelain)" ]]; then
  echo "error: uncommitted changes; commit first so the image matches a commit" >&2
  exit 1
fi
SHA="$(git rev-parse --short HEAD)"
IMAGE="$REGION-docker.pkg.dev/$GCP_PROJECT/rustacean/app:$SHA"

echo "==> Build $IMAGE on Cloud Build ($BUILD_MACHINE)"
gcloud builds submit . \
  --project "$GCP_PROJECT" --region "$REGION" \
  --tag "$IMAGE" --machine-type "$BUILD_MACHINE" --timeout 7200s

echo "==> Deploy $SERVICE"
gcloud run deploy "$SERVICE" \
  --project "$GCP_PROJECT" --region "$REGION" --image "$IMAGE" \
  --min-instances 0 --max-instances 3 --concurrency 80 --cpu 1 --memory 512Mi \
  --port 8080 --allow-unauthenticated --labels app=rustacean-3d

echo "==> Check the configuration (AC-001-4)"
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
expect "min instances" "$(describe "spec.template.metadata.annotations.'autoscaling.knative.dev/minScale'")" "0"
expect "max instances" "$(describe "spec.template.metadata.annotations.'autoscaling.knative.dev/maxScale'")" "3"
expect "concurrency" "$(describe spec.template.spec.containerConcurrency)" "80"
expect "cpu" "$(describe spec.template.spec.containers[0].resources.limits.cpu)" "1"
expect "memory" "$(describe spec.template.spec.containers[0].resources.limits.memory)" "512Mi"

echo "==> Check the live service (AC-001-3)"
URL="$(describe status.url)"
# First request after a deploy may start a new instance: record its latency (spec 001 edge cases).
first="$(curl -fsS -o /dev/null -w '%{time_total}' "$URL/healthz")"
echo "first request: ${first}s"
expect "GET /healthz" "$(curl -fsS "$URL/healthz")" "ok"
if curl -fsS "$URL/" | grep -q '<h1>rustacean-3d</h1>'; then
  echo "ok   GET / renders the app"
else
  echo "FAIL GET / does not render the app" >&2
  exit 1
fi
echo "==> Deployed $IMAGE to $URL"
