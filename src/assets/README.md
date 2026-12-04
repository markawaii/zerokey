# Product imagery

The Superlight PNGs are original product images from Logitech G, stored locally so ZeroKey does not fetch external images at runtime.

- [Product page](https://www.logitechg.com/en-us/shop/p/pro-x-superlight-wireless-mouse)
- [Black PNG source](https://www.logitechg.com/content/dam/gaming/en/products/pro-x-superlight/pro-x-superlight-black-gallery-6.png)
- [White PNG source](https://resource.logitechg.com/content/dam/gaming/en/products/pro-x-superlight/pro-x-superlight-white-gallery-6.png)

Product images and Logitech trademarks belong to Logitech. The Octicons license in this directory applies to the GitHub mark, not to the Logitech product photographs.

## Attack Shark X85 Pro Lavender

- [Official product page](https://attackshark.com/products/attack-shark-x85pro-tri-mode-gasket-mechanical-keyboard)
- [PNG from the official image CDN](https://attackshark.com/cdn/shop/files/1-1_9a6d15a7-ec6b-4d80-9a73-dd6ca1ff267a.jpg?v=1768995455&width=800&format=png)

The image is the manufacturer's white/lavender variant. Product imagery and Attack Shark trademarks belong to their respective owners. The photograph appears in the device cover and the optional interactive photo view; clickable hotspots retain the original code-based USB slot mapping.

`x85-pro-lavender-cutout.png` is a background-extracted derivative of the official photo, prepared with imagegen for a transparent device card. The detached USB receiver was removed; the original source PNG remains available alongside it.

## User-selected GK61 and GamaKay LK67 covers

- `gk61-blue-pink-source.webp`: [official GK61 Pro page selected by the user](https://skyloong.vip/products/60-keyboard-gk61-pro), [original blue/pink image](https://cdn.shopify.com/s/files/1/0598/8093/1517/t/35/assets/gk61-pro-bluepink-1689646360201.webp?v=1689646371). This newer user-selected cover replaces the black GK61/SK61 illustration. It is a card illustration; it does not add the GK61 Pro's central knob or split-spacebar features to the GK61X driver.

These references were selected by the user through Google Images. They are used only as device-card illustrations, not as protocol or hardware-compatibility evidence.

- `lk67-blue-source.jpg`: [user-selected blue/coral GamaKay LK67 listing](https://www.amazon.sg/GK-GAMAKAY-LK67-Mechanical-Bluetooth/dp/B09T77TBHT), [original image](https://m.media-amazon.com/images/I/81TFlSUaVlL.jpg).
- `gk61-blue-pink-cutout.png` and `lk67-blue-cutout.png` are transparent cutouts prepared with the built-in imagegen tool. The source photographs remain alongside them. Product imagery and trademarks belong to their respective owners.

Edit instructions for both cutouts: remove only the white background and large blank margins; preserve the complete keyboard, original layout, key legends, colors, RGB, knob where present, perspective and proportions; do not add or remove parts; output a tightly framed landscape PNG with real alpha transparency and small even margins. The cards load the resulting files locally and do not contact image hosts.

GK61 blue/pink edit instructions (built-in imagegen): remove only the white background, detached drop shadow and large empty margins; preserve the full black case, blue keycaps, pink Esc and Enter, both pink split spacebars, central knob, labels, layout, colors and proportions; tightly frame on a transparent landscape canvas.

## User-selected HyperX Cloud Flight S cover

- [User-provided image](https://cl-cenco-pim-resizer.ecomm.cencosud.com/unsafe/adaptive-fit-in/640x0/filters:quality(75)/prd-cl/product-medias/12f149a1-73ff-4de9-a947-efd8ff9c297a/MKYN9U3QMP/MKYN9U3QMP-1/1737468919893-MKYN9U3QMP-1-0.png)

The server responds with WebP despite the `.png` URL. `cloud-flight-s-source.webp` preserves that response; `cloud-flight-s.png` is its deterministic PNG conversion. `cloud-flight-s-cutout.png` is the transparent derivative used by the local hub and workspace. Product imagery and HyperX trademarks belong to their respective owners; this source does not establish an open redistribution license.

Built-in imagegen edit prompt: remove only the white background (including inside the headband); preserve the black headset, HyperX logo, textures, microphone boom, perspective and proportions; preserve the full product with small margins; output genuine transparent PNG. No runtime requests to the image host.

## Logitech G903 / G513

Original transparent PNGs from Logitech G, loaded locally with no runtime requests:

- `g903-black.png`: [official top view](https://resource.logitechg.com/content/dam/gaming/en/products/g903-hero/2025-update/g903-lightspeed-mouse-top-angle-gallery-1.png), 2500 × 2160. This G903 HERO photograph illustrates the shared G903 enclosure; it is not evidence of firmware compatibility. The SVG viewport frames the complete product without rewriting the PNG.
- `g513-carbon.png`: [official G513 Carbon gallery, top view](https://resource.logitechg.com/content/dam/gaming/en/products/g513/g513-carbon-gallery-2.png), 1384 × 1038. The original includes a wrist rest and cable. The interactive photo viewport frames the keyboard body; `g513-photo-layout.json` contains visual-only hitboxes. RGB slot and HID addresses remain in `g513-layout.json`.

Product photographs and trademarks belong to Logitech; no open redistribution license is asserted. These images do not indicate endorsement or physical hardware validation.
