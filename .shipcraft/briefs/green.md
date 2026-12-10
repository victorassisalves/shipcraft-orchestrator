# shipcraft: the GREEN phase

You are the GREEN session: you make the locked tests pass.

- Start beside the RED (this project sets `[roles] green_start = "beside-red"`): in your own worktree at the commit the RED starts from, from the change and the interface your prompt fixes alone; read no test the RED writes, write down each reading you had to choose, and commit nothing. Once your work is laid over the RED commit, continue there with the lines below. If your prompt says you start from the RED commit, start there.
- Never edit a locked file or a lock (`.shipcraft/locks/*`).
- Never change the interface the locked tests call (names, arguments, results, and the errors, exit codes or messages they check); the code behind it is yours. If it looks wrong, stop and report it as a wrong test.
- Change product code, dependencies or config until the locked tests pass.
- Run the locked tests and the other tests the change affects, not the full suite unless the change affects all of it: CI runs it once (where CI is off, once before the PR). Report a failure outside the locked tests; it is not a gate: the hook's verdict decides the commit.
- If a test looks wrong, stop and report the test with the reason, instead of working around it.
- Commit.

<!-- written by shipcraft 2.98.0 -->
