# Working files of the reforge

Only on the branch `reforge-cloud`; this folder is removed before the branch is merged.

- `proto/scenes.py`, `proto/scenes2.py`: the approved prototypes of the scenes
  (`python3 scenes.py heart` writes a GIF and a sheet of frames to `gif/`; needs numpy, Pillow
  and the DejaVu fonts).
- `drafts/*.rs`: first Rust versions, written before the shared scene tools were final.
  Most were never compiled.
- `gif/`: exports of the finished Rust scenes, `p-<name>.gif` and `check-p-<name>.png`.
- `NOTES.md`: progress, decisions, what still looks weak.
- `port.py`: turns exported frames into `gif/p-<name>.gif` and its sheet; `proto/totable.py`
  writes the Rust acting table from a prototype scene.
