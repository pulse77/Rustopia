
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Monochrome::DrawHill(int, CL_Vec2<float>) */

void __thiscall
Background_Monochrome::DrawHill(Background_Monochrome *this,int param_1,float *param_3)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_70;
  float fStack_6c;
  long local_68;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00c00ce8 with catch @ 00c010dc */
                    /* catch() { ... } // from try @ 00c00cfc with catch @ 00c010e4 */
                    /* catch() { ... } // from try @ 00c00d0c with catch @ 00c010ec */
  local_68 = ___stack_chk_guard;
  fVar5 = *(float *)(this + 0x20);
  fVar6 = fVar5 * 0.001953125;
                    /* catch() { ... } // from try @ 00c00d4c with catch @ 00c01134 */
  fVar3 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar3;
                    /* catch() { ... } // from try @ 00c00d60 with catch @ 00c0113c */
    fVar3 = fVar6 * 512.0 + fVar4;
                    /* catch() { ... } // from try @ 00c00d70 with catch @ 00c01144 */
  } while (fVar3 < 0.0);
  fVar3 = *(float *)(this + 0x24) + 2.0;
  if (param_1 != 2) {
    if (param_1 == 1) {
      fVar2 = 60.0;
    }
    else {
      if (param_1 != 0) {
        fVar3 = (fVar3 - (float)((2 - param_1) * 0x16) * fVar6) + 1.0;
        goto LAB_00c011a8;
      }
      fVar2 = -46.0;
    }
    fVar3 = fVar3 + fVar6 * fVar2;
  }
LAB_00c011a8:
  if (fVar4 <= fVar5) {
    do {
      local_70 = fVar6;
      fStack_6c = fVar6;
      Surface::BlitScaled(fVar4,fVar3,0,*(long *)(this + 0x118) + (long)param_1 * 0x60,&local_70,4,
                          0xffffffff,0);
      fVar4 = fVar6 * 512.0 + fVar4;
    } while (fVar4 <= fVar5);
  }
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

