
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_GrowchHappy::DrawHill(int, CL_Vec2<float>) */

void __thiscall
Background_GrowchHappy::DrawHill(Background_GrowchHappy *this,int param_1,float *param_3)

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
                    /* catch() { ... } // from try @ 00b096c8 with catch @ 00b0a1f4 */
  local_68 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b096dc with catch @ 00b0a1fc */
  fVar5 = *(float *)(this + 0x20);
  fVar6 = fVar5 * 0.001953125;
                    /* catch() { ... } // from try @ 00b098e0 with catch @ 00b0a234 */
  fVar3 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar3;
    fVar3 = fVar6 * 512.0 + fVar4;
  } while (fVar3 < 0.0);
  fVar3 = *(float *)(this + 0x24) + 2.0;
  if (param_1 != 2) {
                    /* catch() { ... } // from try @ 00b098f4 with catch @ 00b0a26c */
    if (param_1 == 1) {
                    /* catch() { ... } // from try @ 00b09928 with catch @ 00b0a284 */
      fVar2 = 60.0;
    }
    else {
      if (param_1 != 0) {
                    /* catch() { ... } // from try @ 00b09950 with catch @ 00b0a294 */
                    /* catch() { ... } // from try @ 00b09964 with catch @ 00b0a29c */
                    /* catch() { ... } // from try @ 00b0997c with catch @ 00b0a2a4 */
        fVar3 = (fVar3 - (float)((2 - param_1) * 0x16) * fVar6) + 1.0;
        goto LAB_00b0a2a8;
      }
                    /* catch() { ... } // from try @ 00b09900 with catch @ 00b0a274 */
      fVar2 = -46.0;
                    /* catch() { ... } // from try @ 00b09914 with catch @ 00b0a27c */
    }
                    /* catch() { ... } // from try @ 00b0993c with catch @ 00b0a28c */
    fVar3 = fVar3 + fVar6 * fVar2;
  }
LAB_00b0a2a8:
  if (fVar4 <= fVar5) {
    do {
      local_70 = fVar6;
      fStack_6c = fVar6;
      Surface::BlitScaled(fVar4,fVar3,0,*(long *)(this + 0x110) + (long)param_1 * 0x60,&local_70,4,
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

