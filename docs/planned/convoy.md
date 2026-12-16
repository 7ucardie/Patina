# Convoy (working name)

**What is running in containers on this Mac?** On a developer's Mac, containers are a second machine
nobody looks at: Redline shows one virtual machine using memory, and Relay shows its forwarded ports,
but not what is inside. Convoy lists the containers, their images, ports, mounts and whether they
restart by themselves.

Repository, when there is one: `7ucardie/Convoy`. Crate: `patina-convoy`. Program: `convoy`.

## What it reads

Through the container tool's own command line, never its socket directly, so Convoy has exactly the
rights the user's own `docker ps` has:

| What | From |
|---|---|
| Containers: name, image, state, started, restart policy | `docker ps --all --format json` |
| CPU and memory now | `docker stats --no-stream --format json` |
| Published ports | the same listing |
| Mounts: volumes and folders of the Mac | `docker inspect` |
| Images and volumes, and their size | `docker system df -v --format json` |
| Images and volumes nothing uses: no container, no compose file Hangar knows | the listings above, compared |

Docker Desktop, OrbStack, Colima and Podman answer the same commands (Podman through `podman`).
No tool found: Convoy says so and shows nothing, it never installs one.

## Rules

- **It looks, it never stops, removes or prunes.** Stopping a container is an action.
- **Only this Mac.** Containers on other machines and clusters are Lookout's.
- No daemon. It asks when opened and on Refresh; `convoy --json` answers and exits.
- Parsing each command's output is a plain function with fixture tests, one fixture per tool.

## Links

Out:

- A published port: Show in Relay, who is connected to it.
- A folder mounted from the Mac: Inspect in RustDU, and Inspect in Hangar when it is a project.
- The virtual machine behind it all: Inspect in Redline.
- A container that restarts by itself: Show in Ignition, next to the tool's own login item.

In:

- Relay, a connection to a forwarded port: "Which container?"
- Hangar, a project with a compose file: "Its containers."

## AI mode

One read-only tool, `convoy --json`, behind its own kind in `ai.share`. Environment variables of a
container are never in it: they hold secrets.

## Not planned

- Starting, stopping, removing, pruning, pulling.
- Logs and a shell into a container: the container tool does that.
- Kubernetes: Lookout.

## Open questions

1. Is this an app, or a tab in Lookout? Lookout already asks kubectl. The case for an app: these
   containers are on this Mac and link to Relay, RustDU and Redline, which Lookout's machines cannot.
2. `docker stats` is slow with many containers: ask it only for the selected row?
3. The name.
