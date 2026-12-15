
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_City::DrawCity(int, CL_Vec2<float>) */

void __thiscall Background_City::DrawCity(Background_City *this,int param_1,float *param_3)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_60;
  float fStack_5c;
  long local_58;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00affc2c with catch @ 00b003e8 */
  local_58 = ___stack_chk_guard;
  fVar5 = *(float *)(this + 0x20);
  fVar2 = *(float *)(this + 0x24);
                    /* catch() { ... } // from try @ 00affc5c with catch @ 00b00444 */
  fVar6 = fVar5 * 0.001953125;
  fVar3 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar3;
    fVar3 = fVar6 * 512.0 + fVar4;
  } while (fVar3 < 0.0);
  if (fVar4 <= fVar5) {
    do {
      local_60 = fVar6;
      fStack_5c = fVar6;
                    /* catch() { ... } // from try @ 00affcc4 with catch @ 00b00484 */
                    /* catch() { ... } // from try @ 00affd08 with catch @ 00b00488 */
                    /* catch() { ... } // from try @ 00affd34 with catch @ 00b0048c */
      Surface::BlitScaled(fVar4,fVar2 + 2.0,0,this + 0xa8,&local_60,4,0xffffffff,0);
      fVar4 = fVar6 * 512.0 + fVar4;
    } while (fVar4 <= fVar5);
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

