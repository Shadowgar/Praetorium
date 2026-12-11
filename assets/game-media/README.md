# Elite Dangerous imagery for Praetorium

Assets borrowed from Elite Dangerous, with permission of Frontier Developments plc under its noncommercial media-usage rules. Praetorium is an independent community project. Frontier Developments plc does not endorse or operate it.

These optional raster files are a separate media collection. The GPL license for Praetorium code does not grant rights to the art. The [Frontier media rules](https://forums.frontier.co.uk/threads/elite-dangerous-media-usage-rules.510879/post-7773248) permit attributable noncommercial fan use and require advance permission for promotional or commercial reuse. The files here are for the noncommercial draft candidate and its evidence. Keep this notice with any copy of the media and review the rights for any future distribution.

| Journal ship ID | Depiction | Official provenance | Derived asset and SHA-256 |
| --- | --- | --- | --- |
| `explorer_nx` | Zorgon Peterson Caspian Explorer | [Frontier ship page](https://www.elitedangerous.com/equipment/starships/caspian-explorer), [Frontier CDN dock image](https://cms-cdn.zaonce.net/2025-11/ed-caspian-dock-image-1920x1080.jpg) | [explorer_nx.png](explorer_nx.png) · `844d992fdc9e81dee031a1165977c409e250829b699912e3b726e09881b4fcd8` |
| `krait_light` | Faulcon DeLacy Krait Phantom | [Frontier ship page](https://www.elitedangerous.com/equipment/starships/krait-phantom), [Frontier CDN shipyard image](https://cms-cdn.zaonce.net/2024-04/ed_kraitphantom_shipyard.jpg) | [krait_light.png](krait_light.png) · `ae549fa6fc038b9308ba7a355dbb7298b0f81149a8dab0ec400751590ede3359` |

Both images depict the official stock ship model in a game hangar. The originals are 1920 × 1080. The derived 520 × 296 PNGs are cropped around the hull, resized with aspect preserved, and palette-optimized. The images do not identify the commander's custom paint, kit or loadout.

The catalogue matches the ship ID from the journal. It also supports separately registered body and station class keys. This collection has no verified body or station assets. When a match is unavailable, the Dashboard shows the recorded name, type and details. Refer to the [permanent design system](../../docs/design/unified-command-workspace/DESIGN_SYSTEM.md#authentic-game-imagery) for future contributions.

Native developer builds can load the collection from the source checkout. For a standalone installation, the app reads an optional `game-media` folder beside the executable. The catalogue verifies image hashes and caches the decoded textures at startup.
