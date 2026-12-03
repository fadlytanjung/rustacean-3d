#!/usr/bin/env bash
# Build the `app` image for linux/amd64 with Cloud Build, deploy it to Cloud Run with the cost caps
# from docs/16 §5, then check it with scripts/check-app.sh (AC-001-3, AC-001-4).
# Caps are set at both levels: `--max` for the whole service, `--max-instances` per revision.
#
# Usage: GCP_PROJECT=cloud-hack2skill REGION=asia-southeast1 scripts/deploy-app.sh
# Optional: BUILD_MACHINE (Cloud Build machine type, default e2-highcpu-8). The build must finish within
# about an hour: Cloud Build's registry token expires then, and on e2-standard-2 it takes ~80 min (docs/16 §2).
set -euo pipefail

: "${GCP_PROJECT:?set GCP_PROJECT (docs/16 §4)}"
: "${REGION:?set REGION (docs/16 §4)}"
BUILD_MACHINE="${BUILD_MACHINE:-e2-highcpu-8}"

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
  --min 0 --max 3 --min-instances 0 --max-instances 3 \
  --concurrency 80 --cpu 1 --memory 512Mi \
  --port 8080 --allow-unauthenticated --labels app=rustacean-3d

echo "==> Deployed $IMAGE"
"$(dirname "$0")/check-app.sh"
