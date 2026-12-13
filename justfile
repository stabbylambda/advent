# List available recipes
default:
    @just --list

# Work on a day of the current year: fetch its input, then run tests (and the solution once they pass) on every save
day n:
    #!/usr/bin/env bash
    set -euo pipefail

    year=$(date +%Y)
    day=$(printf '%02d' "$((10#{{n}}))")
    dir="$year/day$day"

    if [[ ! -d "$dir" ]]; then
        ./scripts/setup "$day" --year "$year"
    fi

    # Inputs live outside this repository; input.txt must be a symlink pointing out of it.
    link="$dir/input.txt"
    if [[ ! -L "$link" ]]; then
        echo "error: $link is not a symlink (run ./scripts/setup $day --year $year)" >&2
        exit 1
    fi
    target=$(readlink -m "$link")
    if [[ "$target" == "$PWD"/* ]]; then
        echo "error: $link points inside the repository ($target)" >&2
        exit 1
    fi

    if [[ ! -s "$target" ]]; then
        mkdir -p "$(dirname "$target")"
        aoc download --input-only --overwrite --year "$year" --day "$((10#$day))" --input-file "$target"
    fi

    cd "$dir"
    cargo watch -x test -x run

# Time a year's solutions in release mode and print a table (e.g. `just bench 2024 --runs 10`)
bench *args:
    ./scripts/bench {{args}}
