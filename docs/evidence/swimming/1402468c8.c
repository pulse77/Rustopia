/* SetCharacterState counterpart of Android NetAvatar 00a9d4a0. Packet +14h and +0Ch are the two
   state masks. Clears pending air jump at avatar +284h. */

void FUN_1402468c8(longlong param_1,longlong param_2)

{
  byte bVar1;
  longlong lVar2;
  float fVar3;
  
  *(undefined4 *)(param_1 + 0x230) = *(undefined4 *)(param_2 + 0x14);
  *(undefined4 *)(param_1 + 0x234) = *(undefined4 *)(param_2 + 0xc);
  *(undefined1 *)(param_1 + 0x284) = 0;
  DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
  if (((0.0 < *(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5) &&
      (*(float *)(param_2 + 0x24) <= 0.0 && *(float *)(param_2 + 0x24) != 0.0)) &&
     (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5 < 0.0)) {
    *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + 0.0;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + 0.0;
  }
  fVar3 = *(float *)(param_2 + 0x20);
  *(float *)(param_1 + 0x278) = *(float *)(param_1 + 0x27c) + fVar3;
  *(float *)(param_1 + 0x270) = *(float *)(param_1 + 0x27c) * 0.5 + fVar3;
  fVar3 = *(float *)(param_2 + 0x24);
  *(float *)(param_1 + 600) = *(float *)(param_1 + 0x25c) + fVar3;
  *(float *)(param_1 + 0x250) = *(float *)(param_1 + 0x25c) * 0.5 + fVar3;
  fVar3 = *(float *)(param_2 + 0x18);
  *(float *)(param_1 + 0x268) = *(float *)(param_1 + 0x26c) + fVar3;
  *(float *)(param_1 + 0x260) = *(float *)(param_1 + 0x26c) * 0.5 + fVar3;
  fVar3 = *(float *)(param_2 + 0x1c);
  *(float *)(param_1 + 0x290) = *(float *)(param_1 + 0x294) + fVar3;
  *(float *)(param_1 + 0x288) = *(float *)(param_1 + 0x294) * 0.5 + fVar3;
  *(uint *)(param_1 + 0x24c) = (uint)*(byte *)(param_2 + 1);
  *(undefined4 *)(param_1 + 0x280) = *(undefined4 *)(param_2 + 0x10);
  *(undefined4 *)(param_1 + 0x23c) = *(undefined4 *)(param_2 + 0x2c);
  *(undefined4 *)(param_1 + 0x240) = *(undefined4 *)(param_2 + 0x30);
  *(undefined4 *)(param_1 + 0x244) = *(undefined4 *)(param_2 + 8);
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    bVar1 = *(byte *)(param_2 + 3);
    lVar2 = FUN_1400a6e70();
    *(uint *)(lVar2 + 0x22c) = bVar1 - 0x80;
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    bVar1 = *(byte *)(param_2 + 2);
    lVar2 = FUN_1400a6e70();
    *(uint *)(lVar2 + 0x230) = bVar1 - 0x80;
  }
  if (*(float *)(param_1 + 0x270) - *(float *)(param_1 + 0x27c) * 0.5 <= 0.0) {
    *(float *)(param_1 + 0x278) = *(float *)(param_1 + 0x27c) + 0.01;
    *(float *)(param_1 + 0x270) = *(float *)(param_1 + 0x27c) * 0.5 + 0.01;
  }
  if (*(float *)(param_1 + 0x280) <= 0.0) {
    *(undefined4 *)(param_1 + 0x280) = 0x3c23d70a;
  }
  fVar3 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  if (fVar3 < *(float *)(param_1 + 0x270) - *(float *)(param_1 + 0x27c) * 0.5) {
    *(float *)(param_1 + 0x278) = *(float *)(param_1 + 0x27c) + fVar3;
    *(float *)(param_1 + 0x270) = *(float *)(param_1 + 0x27c) * 0.5 + fVar3;
  }
  fVar3 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  if (fVar3 < *(float *)(param_1 + 0x280)) {
    *(float *)(param_1 + 0x280) = fVar3;
  }
  return;
}
