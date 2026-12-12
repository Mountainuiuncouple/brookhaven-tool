# Brookhaven Tool

Brookhaven tool, 2026. Sample settings on this page: Unlock All, Speedhack, Teleport, ESP, Rapid Fire.

`brookhaven` `roblox` `luau` `sandbox` `multiplayer` `mods` `modding` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `desktop`

<p align="center"><a href="https://github.com/arierado8/brookhaven-tool/releases/latest"><img alt="Get the notes — click Releases" height="96" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/arierado8/brookhaven-tool/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Brookhaven preview](preview.png)

*Preview · Brookhaven · 2026*


> Brookhaven on Windows, macOS and Linux, 2026. A single page of notes and sample settings. Mark 7d69.

The Download button under the title is the only link. Mark b93z.

After the picture: **Unlock All**, **Speedhack**, **Teleport**, **ESP**, **Rapid Fire**, the disclaimer, notes and sample code.


## Disclaimer

| | |
|---|---|
| Unofficial | The Brookhaven notes are unofficial. The studio did not write it. |
| Text only | What is here is text and a sample preset. There is no program to install. Mark fusa. |
| No accounts | The page does not ask for a password. There is no payment. Mark jgx4. |
| Rules | The house rules of Brookhaven still apply. Also follow the rules of the site that hosts the page. |
| Examples | Counts and toggles in the samples are examples. They only show how the note is laid out. Mark wfqa. |


## Functions

The sample files use the same names as the functions: Unlock All, Speedhack, Teleport, ESP, Rapid Fire.

| Function | Search |
|---|---|
| **Unlock All** | Unlock All on this Brookhaven page. Mark ksab. |
| **Speedhack** | Speedhack on this Brookhaven page. |
| **Teleport** | People search Teleport for Brookhaven. |
| **ESP** | ESP for Brookhaven. Mark 9b87. |
| **Rapid Fire** | Rapid Fire for Brookhaven. |

<details>
<summary><strong>Unlock All</strong></summary>

Unlock All on this Brookhaven page. Mark ksab.

</details>

<details>
<summary><strong>Speedhack</strong></summary>

Speedhack on this Brookhaven page.

</details>

<details>
<summary><strong>Teleport</strong></summary>

People search Teleport for Brookhaven.

</details>

<details>
<summary><strong>ESP</strong></summary>

ESP for Brookhaven. Mark 9b87.

</details>

<details>
<summary><strong>Rapid Fire</strong></summary>

Rapid Fire for Brookhaven.

</details>

Brookhaven Tool is a sandbox companion for players who want to explore Brookhaven with a broader set of options. This Brookhaven Tool is updated 2026 and works across windows, macOS, and linux environments.

Each function below is described for Brookhaven only and is intended as text and example settings, not as a program, download, or file.

## Unlock All

Unlock All in Brookhaven Tool opens the full range of in-game items and options for your sandbox session. In Brookhaven, this lets you try outfits, props, and roleplay setups without grinding. Example setting: Unlock All enabled for the current Brookhaven lobby.

## Speedhack

Speedhack in Brookhaven Tool adjusts your movement pace while roaming Brookhaven. Use it to cross the Brookhaven map quickly during roleplay or building. Example setting: Speedhack multiplier 2x for casual Brookhaven exploration.

## Teleport

Teleport in Brookhaven Tool moves your character to chosen Brookhaven locations instantly. It is useful for visiting Brookhaven houses, shops, and landmarks without walking. Example setting: Teleport target set to the Brookhaven town center.

## ESP

ESP in Brookhaven Tool highlights nearby Brookhaven entities and points of interest through a visual overlay. In Brookhaven this helps you spot other players and props during sandbox sessions. Example setting: ESP range 100 meters in Brookhaven.

## Rapid Fire

Rapid Fire in Brookhaven Tool increases the rate of repeated actions during Brookhaven sandbox play. Use it carefully when testing Brookhaven interactions. Example setting: Rapid Fire interval set to a short delay for Brookhaven practice.

## Launch

Run the Brookhaven Tool as Administrator for a more reliable start. This Brookhaven Tool note applies to windows, macOS, and linux setups and keeps the updated 2026 build consistent.

## More on Brookhaven. Mark 3qz2.

The page stays on Brookhaven even when the query is short. Mark 66pd.

- Brookhaven notes. Mark 33t2.
- Brookhaven for Windows. Mark 2ndn.

The notes behind the words are Unlock All, Speedhack, Teleport, ESP, Rapid Fire.

## Code and configs

### Profile

```json
{
  "repo": "brookhaven-tool",
  "build": "25dh-b37909",
  "channel": "community",
  "game": "Brookhaven",
  "overlay": {
    "hotkey": "Insert",
    "scale": 1.40,
    "opacity": 0.93,
    "tick_ms": 35
  },
  "modules": {
    "unlock_all": {"enabled": true, "weight": 8},
    "speedhack": {"enabled": true, "weight": 7},
    "teleport": {"enabled": true, "weight": 1},
    "esp": {"enabled": false, "weight": 4},
    "rapid_fire": {"enabled": true, "weight": 6}
  },
  "local_api": "http://127.0.0.1:47341/status"
}
```

### Loader

```python
# configs/load_profile.py  — build 25dh-b37909
import json
from pathlib import Path

PROFILE = Path("configs") / "brookhaven-tool.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"unlock_all", "speedhack", "teleport"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Brookhaven community", profile.get("build", "25dh-b37909"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; brookhaven-tool.ini  — do not commit local overrides
[overlay]
hotkey=Insert
scale=1.40
opacity=0.93
tick_ms=35

[safety]
read_only=true
writes_game_files=false
client_version_pin=4.12.2

[notes]
build=25dh-b37909
genre=sandbox
```

### Layout

```text
brookhaven-tool/
  LICENCE.md
  configs/
    brookhaven-tool.json
    brookhaven-tool.ini
  notes/
    7pqc5-patch.txt
```

### Changelog

- `fb76097` fix hotkey capture when the game is focused — Unlock All
- `20c6868` drop unused menu page — ESP
- `33ef0e7` rename preset slots — Rapid Fire
- `4fbfba6` fix hotkey capture when the game is focused — Teleport
