# Niri utils
This is a minimalist project to change the value of overview zoom in niri based on the number of workspaces.

## Setup
The script expects  ~/.config/niri/overview.kdl to exists
with file should contains all niri settings related to overview
and be imported in main niri config.

```kdl
import ("overview.kdl")
```

## Usage
Clone this repo.
then compile the project

```sh
git clone https://github.com/C4n4m1/niri_auto_overview
cd niri_auto_overview
cargo build --release
```

You can add the created binary to your path.

```sh
cp ./target/release/niri_auto_overview ~/.local/bin/niri_util
```

and then start the program at start up

```sh
spawn-sh-at-startup "~/.local/bin/niri_utils"
```
