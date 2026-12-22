# flo2-core as a container, made as reflow2 0.105.0's is (detailed design 13, R9, "As built"): user 1000:1000, the
# volume /data, port 8080, and a health check that asks /readyz, so flo2.io's start command works on it.
#
# Build it with docker/build.sh, which gathers the three files this recipe reads, and try it with docker/smoke.sh.
#
# Nothing is compiled here. The program copied in is the one the release built on ubuntu-22.04 and packed
# (.github/workflows/release.yml), so the image holds exactly the program a person installs.

# The machine the release builds on: a program linked against a newer C library than the image's does not start.
ARG BASE=ubuntu:22.04
FROM ${BASE}

# As in reflow2's image: the certificates a program put beside or in front of this one expects to find.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# The account's number is fixed, so `chown -R 1000:1000 <folder>` on the host is all a mounted folder needs. It is
# made only where the base has none: ubuntu:24.04 already holds an account 1000.
RUN set -eu; \
    if ! getent group 1000 > /dev/null; then groupadd --gid 1000 flo2-core; fi; \
    if ! getent passwd 1000 > /dev/null; then \
      useradd --uid 1000 --gid 1000 --create-home --shell /usr/sbin/nologin flo2-core; \
    fi; \
    mkdir -p /data; \
    chown 1000:1000 /data

COPY --chown=root:root --chmod=0755 flo2-core /usr/local/bin/flo2-core
COPY --chown=root:root --chmod=0755 entry.sh /usr/local/bin/flo2-core-entry

# Every design lives under /data, each at /data/<name>/.reflow2/graph with its identity file, graph.id.json, beside
# the store: mount the folder that holds the designs, never one store. Use a disk of the machine's own: the lock that
# lets one program open a store is not reliable on a network disk.
VOLUME ["/data"]

USER 1000:1000
WORKDIR /data
EXPOSE 8080

# glibc reads this before the program runs, so only whoever starts it can set it. reflow2 measured it on a server
# that had exported a large design: less than half the memory kept, with the same writes a second.
ENV MALLOC_ARENA_MAX=2

# Ready is GET /readyz answered 200, not a port that listens. It is asked in bash, since the image holds no HTTP client.
HEALTHCHECK --interval=30s --timeout=3s --start-period=60s --retries=3 \
    CMD bash -c 'exec 3<>/dev/tcp/127.0.0.1/8080 && printf "GET /readyz HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n" >&3 && head -n1 <&3 | grep -q " 200 "' || exit 1

# The settings it reads and the flags it passes are in docker/entry.sh. It ends by becoming the program, so a stop
# sent to the container reaches the program itself, which closes every design within the 10 seconds docker waits.
#
# flo2-core checks no token and no password. Publish the port on 127.0.0.1 only, behind the gateway that names each
# caller, and give docker a limit on its log (`--log-opt max-size=10m --log-opt max-file=3`), which has none of its own.
ENTRYPOINT ["/usr/local/bin/flo2-core-entry"]
