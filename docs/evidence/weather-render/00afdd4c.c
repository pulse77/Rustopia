
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Default::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Default::DrawHill(Background_Default *this,int param_1,float *param_3)

{
  undefined4 uVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar2 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afabcc with catch @ 00afdd84 */
  local_78 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afabfc with catch @ 00afdd8c */
  fVar6 = *(float *)(this + 0x20);
  fVar7 = fVar6 * 0.001953125;
                    /* catch() { ... } // from try @ 00afac90 with catch @ 00afddc4 */
  fVar4 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar5 = fVar4;
                    /* catch() { ... } // from try @ 00afacd0 with catch @ 00afddcc */
    fVar4 = fVar7 * 512.0 + fVar5;
  } while (fVar4 < 0.0);
  fVar4 = *(float *)(this + 0x24) + 2.0;
                    /* try { // try from 00afddf0 to 00bfddfb has its CatchHandler @ 00aff254 */
  if (param_1 != 2) {
    if (param_1 == 1) {
      fVar3 = 60.0;
    }
    else {
      if (param_1 != 0) {
                    /* try { // try from 00afde28 to 00bfde57 has its CatchHandler @ 00afde5c */
        fVar4 = (fVar4 - (float)((2 - param_1) * 0x16) * fVar7) + 1.0;
        goto LAB_00afde38;
      }
      fVar3 = -46.0;
    }
    fVar4 = fVar4 + fVar7 * fVar3;
  }
LAB_00afde38:
  uVar1 = 0x28ff00ff;
  if (this[0x9c] == (Background_Default)0x0) {
    uVar1 = 0xffffffff;
  }
  if (fVar5 <= fVar6) {
                    /* catch() { ... } // from try @ 00afde28 with catch @ 00afde5c */
                    /* catch() { ... } // from try @ 00afada0 with catch @ 00afde60 */
    do {
                    /* catch() { ... } // from try @ 00afadb4 with catch @ 00afde68 */
                    /* catch() { ... } // from try @ 00afadc8 with catch @ 00afde70 */
      local_80 = fVar7;
      fStack_7c = fVar7;
                    /* catch() { ... } // from try @ 00afaddc with catch @ 00afde78 */
                    /* catch() { ... } // from try @ 00afadf0 with catch @ 00afde80 */
      Surface::BlitScaled(fVar5,fVar4,0,*(long *)(this + 0x118) + (long)param_1 * 0x60,&local_80,4,
                          uVar1,0);
      fVar5 = fVar7 * 512.0 + fVar5;
    } while (fVar5 <= fVar6);
  }
  if (lVar2 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

