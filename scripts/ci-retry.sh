#!/bin/sh
# Run a command up to <attempts> times, <delay> seconds apart, until it passes.
# Exits with the last attempt's status.
#
# Usage: ci-retry.sh <attempts> <delay> <command> [argument...]
#
# For CI steps that download from a third party, where a cut connection fails
# the whole job: such a failure is a script_failure, which the `default:` retry
# of .gitlab-ci.yml leaves out so that real build failures are not retried.
# Wrap only the download step: everything else in the job still fails at once.
# tests/network_retry_ci_contract.rs covers it.
set -u

attempts=$1
delay=$2
shift 2

attempt=1
while :; do
  "$@" && exit 0
  status=$?
  if [ "$attempt" -ge "$attempts" ]; then
    echo "ci-retry: attempt $attempt of $attempts failed (exit $status), giving up: $*" >&2
    exit "$status"
  fi
  echo "ci-retry: attempt $attempt of $attempts failed (exit $status), retrying in ${delay}s: $*" >&2
  sleep "$delay"
  attempt=$((attempt + 1))
done
