# ADR-012 amendment: the run's cancel token lives in the support layer, and `main` returns every exit code

Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).

Implementation at main: implemented by item 081; item 096 makes a cancelled run return.

## Change to the Decision section

Add the items below. Where they disagree with the Decision or with the earlier ADR-012 amendments (`adr-012-amendment-orq-app.md` among them), they replace it; every other item stays as it is.

- The cancel token of a run is `orq_platform::Cancel`, in the support layer beside the command runner (`adr-011-amendment-command-runner.md`). It is portable and has no `cfg` arms, so it is not one of the layer's OS-specific operations. The git, gh and shipcraft adapters take it with `with_cancel`, and the runner stops a short-class call when it is set, as item 055's stop flag did.
- The run use case in `orq-app` takes the token and returns either the run's result or an interrupted outcome (`orq_app::run::RunEnd`). It runs the core's run on a thread of its own through `orq_platform::until_cancelled`, so the caller gets control back once the token is set, without waiting for the core.
- The signal handlers of `orq run` set the flag the token watches and record the first signal. `main` writes the interrupt refusal and returns 128 + n. No crate calls `process::exit`, `process::abort`, `libc::exit` or `libc::_exit`, and `orq-arch` checks it.
- `orq queue`'s exit on a second signal, from its own handler, stays as the entry point's own; the queue loop is not part of this change.
- The parks that keep the core still after a cancel (the adapters' gates and the run's own park) stay until item 096, which makes a cancelled run return. Until then the run's thread stays parked while `main` returns, and the process exit ends it, as it ends the item lock's hold (item 027) and the run lock.
