/* 5.63 avatar clothing tint excerpts, Ghidra MCP decompile 2026-12-19.
   AvatarRenderer: +0x38 skinTint, +0x3c otherTint (5.43 AvatarRenderer::Render passes
   skinTint/otherTint in the same argument positions). ItemInfo +0x58 visual effect. */

/* FUN_14041bfc0 = RenderShirt (shirt 0x1cda / hat 0x1cdc 6-frame special, called with
   (+0x38, +0x3c) right after the shoes/pants block, as 5.43 RenderShirt 140a8bf40). */
      if (*(int *)(lVar10 + 0x58) != 0xe) {
        param_5 = param_6;            /* effect 14 SKINTINT keeps skinTint, else otherTint */
      }

/* 14041a290 RenderPants(this, x, y, id, otherTint(+0x3c), pantsColour, flip, row):
   colour = FUN_1403fd040(this, item, otherTint); no effect-14 test anywhere.
   FUN_1403fd040: effect 0x15 and alpha > 0xe0 -> ColorCombine(overlay colour (+0xcc) of
   shirt id + 1, colour) -- pants follow the shirt's second colour, not skin. */

/* FUN_1404102a0 = RenderFaceItem */
  uVar6 = FUN_1403fd040(param_1,piVar13,param_5);
  uVar1 = piVar13[0x16];
  if (uVar1 == 0xe) {
    uVar8 = *(uint *)(param_1 + 0x38);   /* effect 14 -> skinTint */
  }
