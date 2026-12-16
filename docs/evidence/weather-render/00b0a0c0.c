
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_GrowchHappy::DrawCloud(int, CL_Vec2<float>) */

void __thiscall
Background_GrowchHappy::DrawCloud(Background_GrowchHappy *this,int param_1,float *param_3)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float local_60;
  float fStack_5c;
  long local_58;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b09690 with catch @ 00b0a0c4 */
                    /* catch() { ... } // from try @ 00b096a4 with catch @ 00b0a0cc */
  local_58 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b09714 with catch @ 00b0a104 */
                    /* catch() { ... } // from try @ 00b0973c with catch @ 00b0a10c */
  fVar4 = *(float *)(this + 0x20);
                    /* catch() { ... } // from try @ 00b0974c with catch @ 00b0a114 */
  fVar5 = fVar4 * 0.0009765625;
  fVar2 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28) -
                      fVar5 * *(float *)(this + 0x120));
  do {
    fVar3 = fVar2;
    fVar2 = fVar5 * 1024.0 + fVar3;
  } while (fVar2 < 0.0);
  if (fVar3 <= fVar4) {
                    /* catch() { ... } // from try @ 00b097e4 with catch @ 00b0a15c */
    do {
      local_60 = fVar5;
      fStack_5c = fVar5;
                    /* catch() { ... } // from try @ 00b097f8 with catch @ 00b0a164 */
                    /* catch() { ... } // from try @ 00b09808 with catch @ 00b0a16c */
      Surface::BlitScaled(fVar3,-fVar5,0,this + 0xb0,&local_60,0,0xffffffff,0);
      fVar3 = fVar5 * 1024.0 + fVar3;
    } while (fVar3 <= fVar4);
  }
  if (lVar1 == local_58) {
                    /* catch() { ... } // from try @ 00b0987c with catch @ 00b0a1b4 */
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00b09890 with catch @ 00b0a1bc */
  __stack_chk_fail();
}

