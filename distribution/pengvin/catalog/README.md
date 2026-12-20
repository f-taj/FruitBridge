# FruitBridge for PengVIn

Browse installs the phone tile and setup files. Close PengVIn after installing the mod. Open a terminal and enter the setup folder:

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-probe/setup"
python3 install.py verify
```

Open INSTALL.md or INSTALL.es.md in this folder. For a fresh virtual phone follow the SDK and Python prerequisites, then use the local image picker in step 7. Keep the original Google Play API 36 revision 7 ZIP compressed. If you already have a prepared profile, reuse it and skip the import. Install the supervisor once:

```bash
python3 install.py install --skip-physical --virtual-lab "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/virtual/android36-play-r7"
```

For both modes, omit `--skip-physical` and configure your authorized USB serial as described in the project README. Enable FruitBridge and VISE and start **FruitBridge (PengVIn)** from the desktop application menu. This preserves your PengVIn mod selection. The ordinary launcher cannot supply the private provider sockets.

For upgrades from the standalone installer, uninstall that managed version with its original installer **before** installing FruitBridge in Browse. Keep the guest. For a catalog update, uninstall the supervisor from this folder first, update the mod in Browse, then repeat setup with the existing profile. To remove it, close PengVIn, run `python3 install.py uninstall` here and then remove the native mod in Browse. Userdata stays on disk.
