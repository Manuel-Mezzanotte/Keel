#!/bin/sh
# Writes the small project the pictures of Keel are taken on (the README's,
# with scripts/readme-shots.sh), with a git history of its own: a regatta
# followed live, in TypeScript, Rust and Python. Nothing in it belongs to a
# real person. The site has the same project in its scripts/.
#
#   scripts/demo-project.sh <new-folder>
set -eu

out="${1:?usage: scripts/demo-project.sh <new-folder>}"
if [ -e "$out" ]; then
  echo "$out is already there: give a new folder" >&2
  exit 1
fi
mkdir -p "$out"
cd "$out"
git init -q -b main

# Every commit has its own author and hour, so the pictures are the same
# each time.
day=1
save() {
  who="$1"
  message="$2"
  git add -A
  stamp="2026-11-$(printf '%02d' "$day")T1$((day % 9)):24:00+0100"
  GIT_AUTHOR_DATE="$stamp" GIT_COMMITTER_DATE="$stamp" \
    git -c user.name="$who" -c user.email="$(echo "$who" | tr 'A-Z ' 'a-z.')@regata.example" \
    commit -q -m "$message"
  day=$((day + 1))
}

mkdir -p src/components src/lib core/src scripts .vscode public

cat > .gitignore <<'X'
node_modules/
dist/
target/
__pycache__/
X
cat > package.json <<'X'
{
  "name": "regata",
  "private": true,
  "type": "module",
  "scripts": {
    "dev": "node scripts/dev.mjs",
    "build": "tsc -b && vite build",
    "test": "vitest"
  },
  "dependencies": {
    "react": "^19.3.1",
    "react-dom": "^19.3.1"
  },
  "devDependencies": {
    "typescript": "^5.9.0",
    "vite": "^8.3.0",
    "vitest": "^4.0.0"
  }
}
X
cat > tsconfig.json <<'X'
{
  "compilerOptions": {
    "target": "ES2023",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "jsx": "react-jsx",
    "strict": true
  },
  "include": ["src"]
}
X
cat > README.md <<'X'
# Regata

Follows a regatta live: where each boat is, the wind it has, and who is
ahead once the handicap is taken off.
X
save "Ada Riva" "Start of the project"

cat > src/lib/wind.ts <<'X'
export type Wind = {
  /** Degrees the wind comes from, 0 is north. */
  from: number;
  /** Speed in knots. */
  knots: number;
};

/** The angle between a boat's heading and the wind, from 0 to 180. */
export function windAngle(heading: number, wind: Wind): number {
  const angle = Math.abs(((heading - wind.from + 540) % 360) - 180);
  return Math.round(angle);
}

/** How the boat is sailing, as the crew would say it. */
export function pointOfSail(angle: number): string {
  if (angle < 35) return "in irons";
  if (angle < 60) return "close-hauled";
  if (angle < 100) return "beam reach";
  if (angle < 150) return "broad reach";
  return "running";
}
X
save "Ada Riva" "Wind angle and point of sail"

cat > src/lib/tide.ts <<'X'
const PERIOD = 12.42;

/** Metres of water over the chart at an hour of the day. */
export function tideAt(hour: number, range = 2.4): number {
  const phase = (hour / PERIOD) * 2 * Math.PI;
  return Number(((range / 2) * (1 + Math.cos(phase))).toFixed(2));
}

/** Whether a boat with this draught clears the bar at that hour. */
export function clearsBar(draught: number, hour: number, bar = 1.1): boolean {
  return tideAt(hour) + bar > draught + 0.3;
}
X
save "Luca Ferri" "Tide height, and whether a boat clears the bar"

cat > src/lib/tide.test.ts <<'X'
import { describe, expect, it } from "vitest";
import { clearsBar, tideAt } from "./tide";

describe("tide", () => {
  it("is highest at midnight", () => {
    expect(tideAt(0)).toBe(2.4);
  });

  it("falls to nothing half a period later", () => {
    expect(tideAt(6.21)).toBe(0);
  });

  it("keeps a deep keel inside at low water", () => {
    expect(clearsBar(1.9, 6.2)).toBe(false);
  });
});
X
save "Luca Ferri" "Tests for the tide"

cat > src/components/Leaderboard.tsx <<'X'
import { useMemo } from "react";
import { pointOfSail, windAngle, type Wind } from "../lib/wind";

type Boat = {
  id: string;
  name: string;
  heading: number;
  speed: number;
  handicap: number;
};

type Props = { boats: Boat[]; wind: Wind };

export function Leaderboard({ boats, wind }: Props) {
  // Fastest first, once the handicap is taken off.
  const ranked = useMemo(
    () => [...boats].sort((a, b) => corrected(b) - corrected(a)),
    [boats],
  );

  return (
    <ol className="leaderboard">
      {ranked.map((boat, place) => {
        const angle = windAngle(boat.heading, wind);
        return (
          <li key={boat.id} data-leader={place === 0}>
            <strong>{boat.name}</strong>
            <span>{pointOfSail(angle)}</span>
            <span>{corrected(boat).toFixed(1)} kn</span>
          </li>
        );
      })}
    </ol>
  );
}

function corrected(boat: Boat): number {
  return boat.speed * boat.handicap;
}
X
cat > scripts/dev.mjs <<'X'
import { createServer } from "node:http";

createServer((_, answer) => answer.end("regata")).listen(5173);
X
cat > src/main.tsx <<'X'
import { createRoot } from "react-dom/client";
import { Leaderboard } from "./components/Leaderboard";
import { fleet, wind } from "./fleet";

createRoot(document.getElementById("root")!).render(
  <Leaderboard boats={fleet} wind={wind} />,
);
X
cat > src/fleet.ts <<'X'
import type { Wind } from "./lib/wind";

export const wind: Wind = { from: 315, knots: 14 };

export const fleet = [
  { id: "ITA-7", name: "Maestrale", heading: 270, speed: 7.2, handicap: 0.94 },
  { id: "FRA-3", name: "Mistral", heading: 255, speed: 7.9, handicap: 0.88 },
  { id: "GRE-1", name: "Meltemi", heading: 280, speed: 6.4, handicap: 1.02 },
  { id: "ESP-9", name: "Levante", heading: 240, speed: 8.1, handicap: 0.85 },
];
X
cat > index.html <<'X'
<!doctype html>
<html lang="en">
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
X
cat > src/styles.css <<'X'
:root {
  --sea: #0c1220;
  --foam: #e6ebf5;
}

.leaderboard li {
  display: grid;
  grid-template-columns: 1fr auto auto;
  gap: 1rem;
}

.leaderboard li[data-leader="true"] {
  color: var(--foam);
}
X
save "Ada Riva" "The leaderboard, with the handicap taken off"

git checkout -q -b forecast
cat > scripts/forecast.py <<'X'
"""The wind for the next hours, from the last readings of the buoys."""

from dataclasses import dataclass


@dataclass
class Reading:
    buoy: str
    hour: int
    knots: float


READINGS = [
    Reading("Punta Alta", 9, 11.5),
    Reading("Punta Alta", 10, 12.8),
    Reading("Secca Nord", 9, 13.1),
    Reading("Secca Nord", 10, 14.6),
]


def trend(readings: list[Reading]) -> float:
    """Knots gained each hour, over every buoy."""
    gained = []
    for buoy in sorted({reading.buoy for reading in readings}):
        series = [r.knots for r in readings if r.buoy == buoy]
        gained.append(series[-1] - series[0])
    return sum(gained) / len(gained)


def forecast(hours: int) -> list[float]:
    latest = max(reading.knots for reading in READINGS)
    slope = trend(READINGS)
    return [round(latest + slope * hour, 1) for hour in range(1, hours + 1)]


if __name__ == "__main__":
    for hour, knots in enumerate(forecast(3), start=11):
        print(f"{hour}:00  {knots} kn")
X
save "Marta Sole" "Forecast of the wind from the buoys"
git checkout -q main

cat > core/Cargo.toml <<'X'
[package]
name = "regata-core"
version = "0.1.0"
edition = "2024"
X
cat > Cargo.toml <<'X'
[workspace]
members = ["core"]
resolver = "3"
X
cat > Cargo.lock <<'X'
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "regata-core"
version = "0.1.0"
X
cat > core/src/main.rs <<'X'
mod handicap;

use handicap::{Boat, corrected};

fn main() {
    let fleet = [
        Boat::new("Maestrale", 7.2, 0.94),
        Boat::new("Mistral", 7.9, 0.88),
        Boat::new("Meltemi", 6.4, 1.02),
    ];
    for boat in &fleet {
        let Boat { name, speed, rating } = *boat;
        let knots = corrected(boat);
        println!("{name:<12} {speed:.1} x {rating:.2} = {knots:.2} kn");
    }
}
X
cat > core/src/handicap.rs <<'X'
/// A boat in the race, with the rating its length and sails give it.
pub struct Boat {
    pub name: &'static str,
    pub speed: f64,
    pub rating: f64,
}

impl Boat {
    pub fn new(name: &'static str, speed: f64, rating: f64) -> Self {
        Self { name, speed, rating }
    }
}

/// The speed that counts for the classification.
pub fn corrected(boat: &Boat) -> f64 {
    (boat.speed * boat.rating * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rating_slows_a_fast_boat() {
        let boat = Boat::new("Mistral", 7.9, 0.88);
        assert_eq!(corrected(&boat), 6.95);
    }

    #[test]
    fn a_slow_boat_gains() {
        let boat = Boat::new("Meltemi", 6.4, 1.02);
        assert!(corrected(&boat) > boat.speed);
    }
}
X
save "Luca Ferri" "Handicap in Rust, with its tests"

stamp="2026-11-$(printf '%02d' "$day")T18:02:00+0100"
GIT_AUTHOR_DATE="$stamp" GIT_COMMITTER_DATE="$stamp" \
  git -c user.name="Ada Riva" -c user.email="ada.riva@regata.example" \
  merge -q --no-ff -m "Merge branch 'forecast'" forecast
day=$((day + 1))

cat > .vscode/tasks.json <<'X'
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "build",
      "type": "shell",
      "command": "cargo build",
      "problemMatcher": "$rustc",
      "group": { "kind": "build", "isDefault": true }
    }
  ]
}
X
cat > .vscode/launch.json <<'X'
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Forecast",
      "type": "debugpy",
      "request": "launch",
      "program": "${workspaceFolder}/scripts/forecast.py"
    },
    {
      "name": "Classification",
      "type": "lldb-dap",
      "request": "launch",
      "program": "${workspaceFolder}/target/debug/regata-core",
      "preLaunchTask": "build"
    }
  ]
}
X
save "Marta Sole" "Tasks and debug configurations"

# A branch of its own, the one the pull request is about.
git checkout -q -b tack-now
cat > src/lib/course.ts <<'X'
/** The marks of the course, in the order they are rounded. */
export const marks = ["Start", "Punta Alta", "Secca Nord", "Finish"];

/** The mark a boat is heading for after rounding this many. */
export function nextMark(rounded: number): string {
  return marks[Math.min(rounded, marks.length - 1)];
}
X
save "Marta Sole" "The marks of the course"

# Changes not committed yet.
python3 - <<'X'
import pathlib

board = pathlib.Path("src/components/Leaderboard.tsx")
text = board.read_text()
text = text.replace(
    "            <span>{corrected(boat).toFixed(1)} kn</span>\n",
    "            <span>{corrected(boat).toFixed(1)} kn</span>\n"
    "            {angle < 35 && <em>tack now</em>}\n",
)
text = text.replace(
    "    () => [...boats].sort((a, b) => corrected(b) - corrected(a)),\n",
    "    () => boats.toSorted((a, b) => corrected(b) - corrected(a)),\n",
)
board.write_text(text)

wind = pathlib.Path("src/lib/wind.ts")
text = wind.read_text()
text = text.replace(
    '  return "running";\n',
    '  if (angle < 170) return "running";\n  return "dead run";\n',
)
wind.write_text(text)
pathlib.Path("src/lib/crew.ts").write_text(
    "/** Who is on board, and what each one does. */\n"
    'export const crew = ["helm", "main", "jib", "bow"];\n'
)
X
git status --short
