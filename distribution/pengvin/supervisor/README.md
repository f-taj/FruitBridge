# FruitBridge Supervisor

This required component manages Android during the running PengVIn title. It requests network access through PengVIn's supported programs API so Android and host ADB can communicate while the game stays isolated. It does not start Android until you select a provider in FruitBridge.

## Configure Android once

Select FruitBridge under Installed for the setup walkthrough. Before starting the game, close PengVIn, open Konsole (or Terminal), and paste:

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup" && python3 install.py verify
```

Follow the [English installation guide](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.md) or [guía en español](https://github.com/f-taj/FruitBridge/blob/main/INSTALL.es.md). Both guides are also in the setup folder. For USB only, follow the Physical Android section. For Virtual Android, prepare the SDK and Python tools, select your own compatible ZIP and install the prepared profile. After setup, launch PengVIn normally with FruitBridge, FruitBridge Supervisor and VISE enabled.

If you already prepared Android, update both FruitBridge components and reuse that profile and the installed tools. Before switching a managed standalone installation to Browse, uninstall it with its original installer first. Before removing this component through Browse, close PengVIn and run `python3 install.py uninstall` from the setup folder. This retains the Android profile and associated userdata.
