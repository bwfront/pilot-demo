# tally

A tiny task list for the terminal.

```sh
tally add Water the plants
tally done 1
tally clear         # remove all done tasks
tally list
tally list --json   # JSON array of {"id", "title", "done"}
```

Tasks are stored in `~/.tally` (override with `TALLY_FILE`).

This repository is a sandbox for demonstrating [Creso Pilot](https://github.com/cresohq/cresoedit/blob/main/docs/creso-pilot.md): agents pick up issues labeled `agent:ready` and open pull requests.
