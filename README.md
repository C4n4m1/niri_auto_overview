# Niri Auto Overview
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
Compile the zig file `auto_ovw.zig` 

```sh
git clone https://github.com/C4n4m1/niri_auto_overview
cd niri_auto_overview
zig build-exe run auto_ovw
```
And exec the created binary on startup.

## TO DO
- [ ] Config File
- [ ] Proper installation in ~/.local/bin/ using zig build system
- [ ] More command options ( one to set config and one to set target file )
