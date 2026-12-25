# Where the pictures come from

1. `prompts.json`: what each picture was asked for, with its seed and size. Drawn with SDXL-Lightning (4 steps, open weights, OpenRAIL++ licence).
2. `cut.py`: finds the subject, inks it onto cream paper and cuts the paper edge. Expects the IS-Net background model at `model/isnet.onnx`.
3. `touch.py`: finishing by hand: the clinic's cross, the blank bus sign, and the storm drain, which is drawn in code.
4. `packart.py`: makes the grass, earth and clover tile without seams, cuts out the marigolds and packs everything into `../art.json`, using the choices in `pick.json`.

`../build.sh` only needs `art.json`, so none of this has to run again to build the game.
