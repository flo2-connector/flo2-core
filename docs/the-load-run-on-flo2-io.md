# The load run on flo2.io's own server: how it is done

**Status: done on 2026-12-23, when the pass mark was not met, and on 2026-12-24, when it was.** Each run waits for the
owner's word on the day (decided on 2026-12-22), and so does another. What it measures, when it passes, and what the
rehearsal and both runs measured are in [the checks](checks.md), section 5, "The load that '100 people at once' means"
and the part after it. This page is for whoever runs it, with the owner there.

It never touches the engine or the designs that serve people. A second program, with 25 made-up designs of its own in
a folder of its own, runs beside them for about forty minutes and is then removed. Nothing in flo2.io's settings is
changed, nothing is restarted, and the gateway does not learn of it.

## 1. What it needs first

- **The owner's word that day**, and a quiet hour: no backup, nightly run or deploy due in the next hour, and nobody
  at work in the last ten minutes.
- **3 GiB of memory available and 5 GiB of disk free.** With less, it is not started.
- **The program to be judged**: the one in the release workflow's archive for the server's kind of machine, its sum
  checked, made into an image with `docker/build.sh --program FILE flo2-core:load` and tried with
  `docker/smoke.sh flo2-core:load`, both on another machine. Nothing is built on the server.

## 2. What is copied over

One new folder, made for this and removed after: `/srv/b8-load`, owned by the account 1000 the container runs as.

| What | From | Size |
|---|---|---:|
| the image, `flo2-core:load` | `docker save flo2-core:load` on the machine it was made on, then `docker load` | about 100 MB |
| `repo/tools/load`, `repo/tools/key-reads` and `repo/crates/tools/tests/captured` | this repository, at the commit the image was built from | about 15 MB |
| `docs`, the 25 made-up designs as documents | made on the test machine by `load.py designs docs`, or there | 70 MB |

The harness needs Python 3.9 or later and nothing beside it. No design of anybody's is read, and no secret is needed.

## 3. The commands

Run from `/srv/b8-load`, each looked at before the next. `load.py` is `python3 -I repo/tools/load/load.py`.

1. **Make the designs** (under a minute). The program in the image imports each into `root`:

   ```sh
   mkdir root && chown 1000:1000 root
   docker run --rm --network none --cpu-shares 64 --user 1000:1000 -v "$PWD:/w" --entrypoint /bin/bash \
     flo2-core:load -c 'for f in /w/docs/[0-9]*.json; do n=$(basename "$f" .json);
       mkdir -p "/w/root/load-$n/.reflow2" &&
       flo2-core --graph-path "/w/root/load-$n/.reflow2/graph" --import "$f" > /dev/null || exit 1; done'
   ```

2. **Start the program** beside everything else, bound to the machine's own loopback address on a port nothing uses,
   with the limits the rehearsal argues for: 1 GiB of memory, 64 designs open, and no finished answer kept:

   ```sh
   docker run -d --name b8-load --memory 1g --memory-swap 1g --cpu-shares 64 --ulimit nofile=16384:32768 \
     --log-opt max-size=10m -p 127.0.0.1:18931:8080 -v "$PWD/root:/data" -e REFLOW2_TRUSTED_GATEWAY=flo2.io \
     flo2-core:load --registry-max-open 64 --replies-kept 0
   ```

   `--cpu-shares 64` is what protects the people using flo2.io: when anything else on the server wants a processor,
   it gets sixteen parts for each one of this container's. `--memory` ends this container, and nothing else, if it
   asks for more.

3. **Try it for one minute** first, and look at section 5's signs while it runs:

   ```sh
   CG=/sys/fs/cgroup/system.slice/docker-$(docker inspect -f '{{.Id}}' b8-load).scope
   nice -n 10 load.py run docs out-try --address http://127.0.0.1:18931 --cgroup "$CG" --disk root --minutes 1 --seed 9
   ```

4. **The run**, ten minutes, and the look at every write:

   ```sh
   nice -n 10 load.py run docs out-64 --address http://127.0.0.1:18931 --cgroup "$CG" --disk root --note '64 open, 1 GiB'
   load.py check out-64 --address http://127.0.0.1:18931
   ```

5. **The run with 8 designs open**, which is how flo2-core was planned to start there, only if the first
   passed and the owner says to go on. The container is removed (`docker rm -f b8-load`), started again as in 2 with
   `--registry-max-open 8`, and 4 is made again into `out-8` with `--seed 2`. In the rehearsal this one was at the edge
   of the pass mark. On 2026-12-24 the rule on the box's load (section 5) stopped it after five minutes.

The first four steps were gone through as they are written here, but for the names, on the test machine on 2026-12-23,
with the stop of section 5 and the removal of section 6.

What it says at the end is the verdict: each tool that has a time limit judged on its own 95%, then all of them, what
was refused, the memory at its highest and what ran then, and whether every write is there. The folders `out-*` hold
counts, times and sizes, and the made-up designs' own words; they are copied back before anything is removed.

## 4. How long it takes, and what people would notice

About forty minutes from the copy to the last look: five to copy and make the designs, two for the trial, twelve for
each run with its check, and the rest to look.

**What people using flo2.io would notice: slower answers at worst, and most likely nothing.** The load takes one or two
of the server's processors, and for some seconds at a time all of them, and gives way when flo2.io's own programs want
one. It writes some 5 MB a second to the disk they share. A call that reads a whole large design could take longer than
usual while it lasts. Nobody is signed out, no design is closed or locked, and no page changes.

## 5. The signs to stop at once, and how

Kept in view in a second window for the whole of it: flo2.io's own status page, `free -m`, `uptime`, and
`docker stats --no-stream` once a minute.

Stop at once when any of these is seen, or when the owner says so:

- flo2.io's status page says anything but up, or a person's call fails or times out;
- less than 1 GiB of memory is available on the server;
- any container but `b8-load` has restarted, or the kernel's log names a program ended for memory other than this one;
- the load is over 8 for two minutes;
- less than 2 GiB of disk is free.

**How:** `docker kill b8-load` in the second window. Nothing it holds is anybody's, so it needs no clean stop. The
harness then finds that the program no longer answers and ends by itself, within a minute; `Ctrl-C` ends it
sooner. Then section 6.

## 6. How everything is removed

Each by its exact name, then looked for:

```sh
docker rm -f b8-load
docker image rm flo2-core:load
cd / && rm -rf /srv/b8-load
docker ps -a --filter name=b8-load ; docker image ls flo2-core:load ; ls -d /srv/b8-load
```

The last line is to find nothing. No volume is made, no setting was changed, and no other container was touched, so
nothing is started again.

## 7. What is done with what it says

The numbers go into [the checks](checks.md), section 5, with the date and the server's size, and the limits it argues
for into [detailed design 13](detailed-design/13-host.md), choice R5, and [detailed design 1](detailed-design/01-store.md),
choice C6. If it does not pass, what failed is said, with its cause, and flo2.io keeps to what it runs.
