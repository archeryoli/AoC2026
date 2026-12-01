year := "2026"

# just new 3  → creates day03.rs from template and fetches input
new day:
    sed 's/aoc::input(1)/aoc::input({{day}})/' template.rs > src/bin/day$(printf %02d {{day}}).rs
    just fetch {{day}}

fetch day:
    mkdir -p inputs
    curl -sf --cookie "session=$AOC_SESSION" \
      -A "github.com/YOU/aoc2026 by you@example.com" \
      https://adventofcode.com/{{year}}/day/{{day}}/input \
      -o inputs/$(printf %02d {{day}}).txt

run day:
    cargo run --release --bin day$(printf %02d {{day}})

test day:
    cargo test --bin day$(printf %02d {{day}})