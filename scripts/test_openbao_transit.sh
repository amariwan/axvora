#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${OPENBAO_TEST_BINARY:-}" ]]; then
  repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  if [[ -x "$repo_root/.tools/bin/bao" ]]; then
    export OPENBAO_TEST_BINARY="$repo_root/.tools/bin/bao"
  fi
fi

if [[ -z "${OPENBAO_TEST_BINARY:-}" || ! -x "${OPENBAO_TEST_BINARY:-}" ]]; then
  echo "OPENBAO_TEST_BINARY must point to an executable OpenBao v2.7.3 binary" >&2
  exit 2
fi

version_output=$("$OPENBAO_TEST_BINARY" version)
if [[ "$version_output" != *"v2.7.3"* ]]; then
  echo "OpenBao integration requires v2.7.3; got: ${version_output%%$'\n'*}" >&2
  exit 2
fi

test_dir=$(mktemp -d "${TMPDIR:-/tmp}/axvora-openbao.XXXXXX")
server_pid=
cleanup() {
  if [[ -n "$server_pid" ]]; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  rm -rf "$test_dir"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

port=$(python3 - <<'PY'
import socket

with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    print(sock.getsockname()[1])
PY
)
export BAO_ADDR="https://127.0.0.1:${port}"
export BAO_TOKEN="axvora-loopback-test-token"
export OPENBAO_ADDR="$BAO_ADDR"
export OPENBAO_TOKEN="$BAO_TOKEN"
export BAO_CACERT="$test_dir/tls/vault-ca.pem"
export OPENBAO_CACERT="$BAO_CACERT"
export OPENBAO_TLS_ROOTS_ONLY=true

mkdir -p "$test_dir/tls"

"$OPENBAO_TEST_BINARY" server \
  -dev \
  -dev-tls \
  -dev-tls-cert-dir="$test_dir/tls" \
  -dev-root-token-id "$BAO_TOKEN" \
  -dev-listen-address="127.0.0.1:${port}" \
  >"$test_dir/server.log" 2>&1 &
server_pid=$!

ready=0
for _ in $(seq 1 50); do
  if "$OPENBAO_TEST_BINARY" status >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 0.1
done
if [[ "$ready" != 1 ]]; then
  echo "isolated OpenBao server did not become ready" >&2
  exit 1
fi

"$OPENBAO_TEST_BINARY" secrets enable transit >/dev/null

cat >"$test_dir/data.hcl" <<'POLICY'
path "transit/datakey/plaintext/*" { capabilities = ["update"] }
path "transit/decrypt/*"           { capabilities = ["update"] }
path "transit/encrypt/*"           { capabilities = ["update"] }
path "transit/rewrap/*"             { capabilities = ["update"] }
POLICY
cat >"$test_dir/admin.hcl" <<'POLICY'
path "transit/keys/*"        { capabilities = ["read"] }
path "transit/keys/+/rotate" { capabilities = ["update"] }
POLICY

"$OPENBAO_TEST_BINARY" policy write axvora-data "$test_dir/data.hcl" >/dev/null
"$OPENBAO_TEST_BINARY" policy write axvora-admin "$test_dir/admin.hcl" >/dev/null
OPENBAO_DATA_TOKEN=$("$OPENBAO_TEST_BINARY" token create \
  -policy=axvora-data -ttl=10m -field=token)
OPENBAO_ADMIN_TOKEN=$("$OPENBAO_TEST_BINARY" token create \
  -policy=axvora-admin -ttl=10m -field=token)
export OPENBAO_DATA_TOKEN OPENBAO_ADMIN_TOKEN

cargo test -p axvora-crypto \
  --features openbao-transit,envelope-age \
  --test openbao_live -- --ignored --nocapture
