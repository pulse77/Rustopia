
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Wolf::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Wolf::DrawHill(Background_Wolf *this,int param_1,float *param_3)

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
                    /* catch() { ... } // from try @ 00b360a0 with catch @ 00b36b18 */
                    /* catch() { ... } // from try @ 00b360e8 with catch @ 00b36b20 */
                    /* catch() { ... } // from try @ 00b36100 with catch @ 00b36b28 */
  local_68 = ___stack_chk_guard;
  fVar5 = *(float *)(this + 0x20);
                    /* catch() { ... } // from try @ 00b3615c with catch @ 00b36b70 */
  fVar6 = fVar5 * 0.001953125;
  fVar3 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar3;
    fVar3 = fVar6 * 512.0 + fVar4;
  } while (fVar3 < 0.0);
  fVar3 = *(float *)(this + 0x24) + 2.0;
                    /* catch() { ... } // from try @ 00b36184 with catch @ 00b36ba8 */
                    /* catch() { ... } // from try @ 00b36198 with catch @ 00b36bb0 */
  if (param_1 != 2) {
    if (param_1 == 1) {
      fVar2 = 60.0;
    }
    else {
      if (param_1 != 0) {
                    /* catch() { ... } // from try @ 00b36234 with catch @ 00b36be8 */
                    /* catch() { ... } // from try @ 00b362e8 with catch @ 00b36bf0 */
        fVar3 = (fVar3 - (float)((2 - param_1) * 0x16) * fVar6) + 1.0;
        goto LAB_00b36bf4;
      }
      fVar2 = -46.0;
    }
    fVar3 = fVar3 + fVar6 * fVar2;
  }
LAB_00b36bf4:
                    /* catch() { ... } // from try @ 00b36324 with catch @ 00b36bf8 */
  if (fVar4 <= fVar5) {
    do {
      local_70 = fVar6;
      fStack_6c = fVar6;
                    /* try { // try from 00b36c1c to 00c36c27 has its CatchHandler @ 00b36dbc */
      Surface::BlitScaled(fVar4,fVar3,0,*(long *)(this + 0x208) + (long)param_1 * 0x60,&local_70,4,
                          0xff,0);
      fVar4 = fVar6 * 512.0 + fVar4;
    } while (fVar4 <= fVar5);
  }
  if (lVar1 == local_68) {
                    /* try { // try from 00b36c54 to 00c36c83 has its CatchHandler @ 00b36c88 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

