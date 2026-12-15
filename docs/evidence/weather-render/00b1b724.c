/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Undersea::Render(CL_Vec2<float>, float) */

void Background_Undersea::Render(float param_1,long param_2)

{
  long lVar1;
  long lVar2;
  long lVar3;
  CL_Rectf aCStack_68 [16];
  undefined4 local_58;
  undefined4 local_54;
  float local_50;
  float fStack_4c;
  long local_48;

  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00b1b750 to 00c1b777 has its CatchHandler @ 00b1bdd8 */
  local_48 = ___stack_chk_guard;
  local_50 = *(float *)(param_2 + 0x20) * 0.125;
  fStack_4c = *(float *)(param_2 + 0x24) * 0.015625;
  Surface::BlitScaled(0,0,0,param_2 + 0xa0,&local_50,0,0xffffffff,0);
                    /* try { // try from 00b1b798 to 00c1b7a3 has its CatchHandler @ 00b1bf5c */
  if (0.1 < param_1) {
                    /* try { // try from 00b1b7a4 to 00c1b7b3 has its CatchHandler @ 00b1c14c */
    lVar3 = 0;
    do {
                    /* try { // try from 00b1b7b4 to 00c1b7bf has its CatchHandler @ 00b1c1bc */
      lVar1 = param_2 + lVar3;
      if (*(int *)(lVar1 + 0x160) != 0) {
        local_58 = *(undefined4 *)(lVar1 + 0x170);
                    /* try { // try from 00b1b7d0 to 00c1b7df has its CatchHandler @ 00b1c1c4 */
        local_54 = *(undefined4 *)(lVar1 + 0x174);
                    /* try { // try from 00b1b7ec to 00c1b7f7 has its CatchHandler @ 00b1c204 */
        Surface::BlitScaled(*(undefined4 *)(lVar1 + 0x164),*(undefined4 *)(lVar1 + 0x168),
                            *(undefined4 *)(lVar1 + 0x16c),param_2 + 0x100,&local_58,5,
                            (int)(*(float *)(lVar1 + 0x17c) * 255.0) + -0x100,0);
      }
      lVar3 = lVar3 + 0x28;
    } while (lVar3 != 0x4b0);
    if (0 < (int)(*(float *)(param_2 + 0x1c) * 255.0)) {
      GetScreenRect();
                    /* try { // try from 00b1b828 to 00c1b83b has its CatchHandler @ 00b1bf5c */
      DrawFilledRect(aCStack_68,(int)(*(float *)(param_2 + 0x1c) * 255.0) - 0x100);
      lVar3 = GetBaseApp();
      *(float *)(param_2 + 0x1c) =
           *(float *)(param_2 + 0x1c) + (float)*(int *)(lVar3 + 0x308) / -1000.0;
    }
  }
  if (lVar2 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
