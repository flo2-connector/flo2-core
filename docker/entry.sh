#!/bin/sh
# The container's entry (detailed design 13, R9, "As built"): it reads the settings reflow2 0.105.0's image reads and
# becomes flo2-core, serving every design in one folder over HTTP. Whatever follows the image's name in `docker run`
# is handed on, so flo2.io's `--registry-max-open 64` reaches the program.
#
#   REFLOW2_REGISTRY_ROOT   the folder of designs, each at <folder>/<name>/.reflow2/graph and served at /g/<id>/.
#                           Not set, it is /data, the image's volume.
#   REFLOW2_BIND            the address listened on inside the container: 0.0.0.0:8080 unless set.
#   REFLOW2_ALLOW_HOST      a host name the server may be reached at, beside the loopback names.
#
# The program itself reads REFLOW2_TRUSTED_GATEWAY, REFLOW2_HTTP_MAX_REQUEST_BYTES and REFLOW2_CHECKPOINT_DIR, which
# names a folder outside the folder of designs. Any other setting is left alone.
#
# Every flag passed here must be one the program takes: it ends at once on a flag it does not know. docker/smoke.sh
# holds that in the container, and crates/host/tests/over_http.rs without one.
set -eu

if [ -n "${REFLOW2_REGISTRY_ROOT:-}" ]; then
  root="$REFLOW2_REGISTRY_ROOT"
elif [ -n "${REFLOW2_GRAPH_PATH:-}" ]; then
  # reflow2's image serves the one design at this place over HTTP. flo2-core has no such way of running, and serving
  # another folder than the one asked for would show the design as missing.
  echo "flo2-core: REFLOW2_GRAPH_PATH names one design, and flo2-core does not serve one design over HTTP: it serves" \
    "every design in one folder. Set REFLOW2_REGISTRY_ROOT to the folder that holds the design's own folder," \
    "<folder>/<name>/.reflow2/graph. Nothing was opened and nothing was written." >&2
  exit 1
else
  root=/data
fi

exec flo2-core --registry-root "$root" "$@" --http "${REFLOW2_BIND:-0.0.0.0:8080}" \
  ${REFLOW2_ALLOW_HOST:+--http-allow-host "$REFLOW2_ALLOW_HOST"}
