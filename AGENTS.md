# Agent instructions

## Releases are the agent's job

The publish workflow runs the binary of the latest GitHub Release. The user never releases by hand.

After any change to the Rust code or to compiled-in data (`Cargo.*`, `src/**`, `data/**`) is committed and pushed to `main`, run `scripts/release.sh` yourself, without being asked. Then watch the `publish` run it triggers (`gh run list -w publish`, `gh run watch <id>`) and check that it succeeds. The task is not done before that.
