#!/usr/bin/env bash
# Starts the image and shows that it serves: that it builds is no evidence that it runs. reflow2 published five images
# that ended at once, on a flag its entry passed and its program no longer took. The release runs this before it
# publishes anything (.github/workflows/release.yml).
#
#   docker/smoke.sh IMAGE [--version VERSION]
#
#     --version   the version the program in the image must say it is
#
# Three containers, each on 127.0.0.1 at a port docker picks, their designs in docker volumes this script makes and
# removes. FLO2_CORE_SMOKE_NAME names them all (flo2-core-smoke-<process number> unless set).
#
#   1. started with nothing said, as `docker run IMAGE`;
#   2. started with flo2.io's start command (flo2's ops/flo2-reflow2-upgrade): the settings, the arguments, the user,
#      the open-file limit; two designs made as flo2.io makes them, one before the start and one after it, each served
#      at its address, a write on one not seen on the other, and the stop;
#   3. one call on a design from a container whose own files cannot be written, as flo2.io's nightly timing runs.
set -euo pipefail

image=""
version=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --version)
      version="${2:?--version needs a version after it}"
      shift 2
      ;;
    *)
      [ -z "$image" ] || { echo "usage: docker/smoke.sh IMAGE [--version VERSION]" >&2; exit 2; }
      image="$1"
      shift
      ;;
  esac
done
[ -n "$image" ] || { echo "usage: docker/smoke.sh IMAGE [--version VERSION]" >&2; exit 2; }

name="${FLO2_CORE_SMOKE_NAME:-flo2-core-smoke-$$}"
bare="$name-bare"
served="$name-served"
running=""
headers="$(mktemp)"

cleanup() {
  docker rm -f -v "$bare" "$served" > /dev/null 2>&1 || true
  docker volume rm "$bare" "$served" > /dev/null 2>&1 || true
  rm -f "$headers"
}
trap cleanup EXIT

say() { printf 'smoke: %s\n' "$*"; }
fail() {
  printf '\nSMOKE FAILED: %s\n' "$*" >&2
  if [ -n "$running" ]; then
    echo "--- the container's log ---" >&2
    docker logs "$running" 2>&1 | tail -40 >&2 || true
    docker inspect "$running" --format 'running={{.State.Running}} exit={{.State.ExitCode}}' >&2 || true
  fi
  exit 1
}

# What the recipe promises, read off the image.
held="$(docker inspect "$image" --format '{{.Config.User}} {{json .Config.Volumes}} {{json .Config.ExposedPorts}} {{json .Config.Env}}')"
for promised in '1000:1000 ' '"/data":{}' '"8080/tcp":{}' '"MALLOC_ARENA_MAX=2"'; do
  case "$held" in *"$promised"*) ;; *) fail "the image does not hold $promised: $held" ;; esac
done
said="$(docker run --rm --network none --entrypoint /usr/local/bin/flo2-core "$image" --version)" \
  || fail "the program in the image does not run"
[ -z "$version" ] || [ "$said" = "flo2-core $version" ] || fail "the program says it is '$said', not flo2-core $version"
say "$image holds $said"

# Wait for the image's own health check, saying at once when the container has ended.
healthy() {
  local status until=$((SECONDS + 180))
  while [ "$SECONDS" -lt "$until" ]; do
    status="$(docker inspect "$running" --format '{{.State.Running}} {{if .State.Health}}{{.State.Health.Status}}{{else}}none{{end}}')"
    case "$status" in
      "true healthy") return 0 ;;
      false*) fail "the container ended with $(docker inspect "$running" --format '{{.State.ExitCode}}'); a flag the program does not take ends it with 2" ;;
      *none) fail "the image has no health check" ;;
      *unhealthy) fail "the health check went unhealthy" ;;
    esac
    sleep 1
  done
  fail "not healthy after 180 seconds: $status"
}
address() { docker port "$running" 8080/tcp | head -n1; }

# 1. As it comes. From outside too: the health check runs inside, and would pass on a port bound to the container's own
# loopback. The host named is one no list holds, as an orchestrator's probe names it.
running="$bare"
docker volume create "$bare" > /dev/null
docker run -d --name "$bare" -p 127.0.0.1::8080 -v "$bare:/data" "$image" > /dev/null
healthy
ready="$(curl -fsS -m 10 -H 'Host: pod-10-0-0-7.internal' "http://$(address)/readyz")" \
  || fail "GET /readyz from outside the container was not answered 200"
say "started with nothing said, it is healthy and answers from outside: $ready"
docker rm -f -v "$bare" > /dev/null

# 2. As flo2.io starts it.
running=""
docker volume create "$served" > /dev/null
opening='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"smoke","version":"0"}}}'

# A design made as flo2.io's gateway makes one, with the program in the image; its id.
made() {
  local answer
  docker run --rm --network none -v "$served:/data" --entrypoint /bin/mkdir "$image" -p "/data/$1/.reflow2" \
    || fail "the folder of design $1 could not be made"
  answer="$(printf '%s\n' "$opening" | docker run --rm -i --network none -v "$served:/data" \
    --entrypoint /usr/local/bin/flo2-core "$image" --graph-path "/data/$1/.reflow2/graph")" \
    || fail "the program that makes design $1 did not end with 0"
  case "$answer" in *'"id":1'*) ;; *) fail "the opening that makes design $1 was not answered: $answer" ;; esac
  docker run --rm --network none -v "$served:/data" --entrypoint /bin/cat "$image" "/data/$1/.reflow2/graph.id.json" \
    | sed -n 's/.*"graph_id": *"\([A-Za-z0-9_-]\{1,128\}\)".*/\1/p'
}
one="$(made one)"
[ -n "$one" ] || fail "no design was made"

# Settings a later start command may carry, and flo2-core does not read, must not stop it: the last two are such.
docker run -d --name "$served" --ulimit nofile=16384:32768 -p 127.0.0.1::8080 -v "$served:/data" \
  -e REFLOW2_REGISTRY_ROOT=/data -e REFLOW2_TRUSTED_GATEWAY=flo2.io --user 1000:1000 \
  -e REFLOW2_PROFILE=full -e REFLOW2_HUB_VIEW_BUDGET_MS=25000 \
  "$image" --registry-max-open 64 > /dev/null || fail "flo2.io's start command failed"
running="$served"
healthy
at="$(address)"
two="$(made two)"
[ -n "$two" ] && [ "$two" != "$one" ] || fail "no second design was made while the container ran"

post() { # post DESIGN MESSAGE [SESSION]
  curl -sS -m 60 -D "$headers" -H 'Content-Type: application/json' \
    -H 'Accept: application/json, text/event-stream' ${3:+-H "Mcp-Session-Id: $3"} -d "$2" "http://$at/g/$1/"
}
session() { # the id of a session opened at DESIGN
  local reply
  reply="$(post "$1" "$opening")" || fail "design $1 did not answer"
  case "$reply" in
    *'BEHIND A TRUSTED GATEWAY (`flo2.io`)'*) ;;
    *) fail "design $1 does not say it is served behind flo2.io: ${reply:0:400}" ;;
  esac
  tr -d '\r' < "$headers" | sed -n 's/^[Mm]cp-[Ss]ession-[Ii]d: *//p'
}
on_one="$(session "$one")"
on_two="$(session "$two")"
[ -n "$on_one" ] && [ -n "$on_two" ] || fail "a design gave no session id"

meta='"_meta":{"reflow2/writes_for":"who:ann"}'
person='{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"create_nodes","arguments":{"nodes":[{"node_type":"Contributor","id":"who:ann","props":{"name":"Ann"}}]}}}'
write='{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"add_requirement","arguments":{"id":"req:only-in-one","name":"Only in one","statement":"This belongs to the first design."},'"$meta"'}}'
read='{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_node","arguments":{"id":"req:only-in-one"},'"$meta"'}}'
# The gateway names who writes, and the design must hold them: Ann is recorded first.
post "$one" "$person" "$on_one" > /dev/null
wrote="$(post "$one" "$write" "$on_one")"
answer="$(post "$one" "$read" "$on_one")"
case "$answer" in
  *"This belongs to the first design"*) ;;
  *) fail "a write on the first design was not read back. The write was answered: ${wrote:0:1500}" ;;
esac
answer="$(post "$two" "$read" "$on_two")"
case "$answer" in
  *"This belongs to the first design"*) fail "the second design answered with the first one's record" ;;
  *'"node":null'*) ;;
  *) fail "the second design did not answer the read: ${answer:0:400}" ;;
esac
say "started as flo2.io starts it, it serves $one, and $two made while it ran, each its own"

# The stop docker sends reaches the program, which closes its designs and ends with 0 before docker would end it.
docker stop "$served" > /dev/null
code="$(docker inspect "$served" --format '{{.State.ExitCode}}')"
[ "$code" = 0 ] || fail "stopped, the container ended with $code, not 0"
log="$(docker logs "$served" 2>&1)"
for id in "$one" "$two"; do
  case "$log" in *"closed design $id (the server is stopping)"*) ;; *) fail "the stop did not close design $id" ;; esac
done
say "stopped, it closed both designs and ended with 0"

# 3. One call from a container whose own files cannot be written, with room only in /tmp and in the design.
answer="$(docker run --rm --network none --read-only --tmpfs /tmp --user 1000:1000 -v "$served:/data" \
  --entrypoint /usr/local/bin/flo2-core "$image" \
  --read-only --graph-path /data/one/.reflow2/graph --call get_node --args '{"id":"req:only-in-one"}')" \
  || fail "one call on the design from a read-only container failed"
case "$answer" in
  *"This belongs to the first design"*) ;;
  *) fail "one call from a read-only container did not read the design: ${answer:0:400}" ;;
esac
say "OK: $image starts, serves, stops, and answers one call from a read-only container"
