# Portrait art

Portraits are assembled at run time from aligned transparent layers. Each person stores
their own choice of face, nose, eyes, hair and colours, so a face never changes. The style
is clean anime linework with restrained shading, chosen on 2026-10-03; the
[direction sheet](verification/portrait_direction.png) is the style reference.

## What ships

Two faces, two noses, two eye styles and three hair options (one is bald), in
`assets/portraits/`, listed in [portrait_catalog.json](../assets/data/portrait_catalog.json).
Children and unknown people use plain silhouettes.

Masters for two more faces, one more nose, one more eye style and five more hairstyles are in
`assets/art-source/portraits/illustrated/`. They are not exported or enabled; that expansion
is deferred. The shipped faces are hard to tell apart below 64 pixels, and dark hair on dark
skin is subdued against the charcoal interface.

## Layer rules

- Layers are untrimmed 512×512 RGBA on the `human_bust_front_v1` rig. Anchors and the safe
  area are in the catalog.
- Draw order: rear hair, shoulders, neck, face, eyes, nose, face ink and mouth, front hair.
- Sources carry grey value and masks carry coverage; skin, hair and iris are tinted at run
  time. The exporter and the game must agree on order and tint.
- Never repaint a shipped layer, because living characters already use it. Add new IDs.
  The exporter checks the shipped files by hash and will not overwrite them.

## Commands

```powershell
.\scripts\generate_portrait_art.ps1                # export, validate, redraw the contact sheet
.\scripts\generate_portrait_art.ps1 -ValidateOnly
```

The [contact sheet](verification/portrait_contact_sheet.png) shows the exported layers at
real sizes. Only `assets/portraits/` is published; the masters and prompts are not.
