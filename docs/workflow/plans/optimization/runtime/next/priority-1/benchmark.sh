#!/bin/sh
set -eu
Q=$(dirname "$0")
case "$1" in
    main)
        python3 -B "$Q/run.py" aa aa --repeats 2
        python3 -B "$Q/run.py" pairs pairs --repeats 10
        ;;
    repeat)
        shift
        python3 -B "$Q/run.py" repeat-aa aa --rows scan "$@" --repeats 2 --offset 1
        python3 -B "$Q/run.py" repeat pairs --rows scan "$@" --repeats 10 --offset 1
        ;;
    *) exit 1 ;;
esac
