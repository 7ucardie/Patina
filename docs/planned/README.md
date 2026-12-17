# Planned apps

Placeholders for apps that have no repository yet. Each file is a design, not a promise: nothing here is
built, in the catalog or in the window. When an app gets its repository, its design moves there and its
file here is deleted.

| Working name | Question it answers | State |
|---|---|---|
| [Pitstop](pitstop.md) | What on this Mac is out of date? | design |
| [Convoy](convoy.md) | What is running in containers on this Mac? | design |
| [Seatbelt](seatbelt.md) | Is this Mac's own protection on, and what is open? | sketch |
| [Gauge](gauge.md) | Is the hardware healthy? | sketch |

The names are working names. All of them follow the suite's rules: they look and never act, they start
when opened and leave no daemon behind, and they come as modules (`<app> --patina-module`) installed
from the catalog, not as compiled-in sections.

## Not an app: DNS in Relay

Which domains a process looks up belongs with its connections, so it is a view in
[Relay](https://github.com/7ucardie/Relay), not an app of its own. It is noted here only so the idea
is not lost; its design belongs in Relay's repository.

## Not an app: hygiene

What is left behind and no longer used: a `node_modules`, a Python environment or a `target` whose
project is gone or untouched for months, a Node or Python version no project asks for, an image no
container uses. Many tools clean these (kondo, npkill, Mole, devclean, `docker system prune`); they
look per folder and they delete. The suite's part is to show them where the question is already asked,
with the links, and to delete nothing:

- **[RustDU](https://github.com/7ucardie/RustDU)**: a folder is named for what it is (dependencies, an
  environment, build output), with whether its project still exists and when it was last touched.
- **[Hangar](https://github.com/7ucardie/hangar)**: it knows the projects, so it can say which installed
  Node and Python versions (nvm, pyenv, uv) no project asks for any more.
- **[Convoy](convoy.md)**: images and volumes no container or compose file uses.

"Orphan" is a plain function with tests in each: an environment is an orphan when the project file that
made it is gone, not when it is old. Old is shown as an age, never as a verdict. Removing stays out of
the apps that look: a command to copy, or Contain. Each design belongs in that app's repository.
