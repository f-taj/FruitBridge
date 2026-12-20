# FruitBridge Supervisor

Enable this component in the launcher's mod list. It follows the running game, starts only the selected Android provider and leaves Android userdata in the per-user FruitBridge directory. No background service or second game instance is needed. The supervisor requests network access through PengVIn’s supported programs API (ABI 1.4), so Android and host ADB can communicate while the game stays network-isolated. Enable this component only if you want that Android access.

If your existing installation has working USB tools or a virtual profile linked under fruitbridge-pengvin/runtime/build/pengvin in your user data directory, keep them. Before moving an existing **standalone mod** into Browse, uninstall it with its own installer to avoid conflicting ownership. Keep its virtual profile, then configure this component again.

For first-time setup, close PengVIn. In a terminal:

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup"
python3 install.py verify
```

Use INSTALL.md or INSTALL.es.md in this folder for the dependencies, local ROM picker and USB selection. Use this supervisor setup folder for those commands. Run `python3 install.py install` for USB only, or provide `--virtual-lab` with the prepared profile for both providers. Open the ordinary PengVIn launcher after setup. Before removing the supervisor through Browse, run `python3 install.py uninstall` here to remove managed user tools while retaining the guest.
