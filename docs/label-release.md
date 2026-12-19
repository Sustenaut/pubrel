# Releasing pubrel by label

pubrel is released the way every enrolled package is: a merged pull request
labelled `release-pubrel` asks the convergence engine to cut the release.

1. **Label before merge.** The `label-release` job reads the labels of the pull
   request that a push to main merged, so a label added after the merge is not seen.
2. **The audit is on main.** `audit/pubrel-<next>.md` must be on main when the
   labelled pull request merges: in that pull request, or merged before it.
3. **check** (`label-release / check`) runs `pubrel ready` and comments the plan
   on the pull request: the version and the change rows it releases. It refuses,
   with a comment, while another release pull request is open.
4. **approve** (`label-release / approve`) waits in the environment
   `release-pubrel`, which only package-release-squad may approve. Once approved,
   it asks the engine with the run's OIDC token. The engine signs with the
   approver's KMS key, opens the release pull request, and merges it. CI on main
   then tags the release.

## When a cut fails

A run asks the engine once, and an environment is approved once per run, so a
failed cut is never retried by re-running the job. Fix the cause, then merge a new
pull request labelled `release-pubrel`. Its run releases everything recorded since
the last tag. `label-release` runs only for a push to main, not for a
`workflow_dispatch`. Don't run `pubrel prepare` by hand meanwhile: an open release
pull request makes the labelled run's check refuse.

## Reading a failed cut's log

When the engine answers that its Job ended without a pull request, the Job's log
says why. The cluster keeps a finished cut Job for a day. The release id is in the
`approve` job's output (`asked the engine to cut pubrel: release ID`), and the Job
is `cut-<id in lower case>-1`. From a checkout of convergence-engine, with the
id written out:

```sh
./with-secrets sh -c 'ssh root@"$SUSTENAUT_SERVER" k3s kubectl -n releases logs -l job-name=cut-20261219t103721z-fe83ac73-1 --all-containers --tail=300 --prefix'
```

A refusal from pubrel itself about its tools, such as `pub --version` saying
"unreleased build", is about the release image the Job runs in, not about pubrel's
main: the fix is in convergence-engine's `release/Dockerfile`, then a new
`CONVERGENCE_RELEASE_IMAGE` digest in release-state.

## When the approve job keeps retrying

The `approve` job asks the engine again while it answers 503, for up to an hour,
then gives up. No cut Job exists then, and the engine's refusal reason is in its
own log, not the job's. From a checkout of convergence-engine:

```sh
./with-secrets sh -c 'ssh root@"$SUSTENAUT_SERVER" k3s kubectl -n convergence logs deploy/engine --since=1h' | grep -i release
```

A 503 leaves nothing behind in the engine, so once the cause is fixed and the
engine's deploy has finished, a retry that is still running goes through. If the
job has already given up, merge a new labelled pull request.

## When the engine refuses to sign

The cut Job prints the engine's reason, such as `{"refused": "not-this-target"}`, in
`pub publish`'s error. Every refusal is also journaled on the release as
`refused-signature`. Objects the engine signed before a refusal were in the Job's own
clone, which is discarded: nothing is published until the release pull request merges.
