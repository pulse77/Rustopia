
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Autumn::RenderForeground(CL_Vec2<float>, float) */

void Background_Autumn::RenderForeground(Background_Customizable *param_1,undefined4 *param_2)

{
  long lVar1;
  float *pfVar2;
  long lVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_6c;
  float local_64;
  float local_60;
  float local_58;
  undefined4 local_50;
  undefined4 local_4c;
  long local_48;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b2e280 with catch @ 00b2ed10 */
  local_48 = ___stack_chk_guard;
  local_50 = *param_2;
  local_4c = param_2[1];
  Background_Customizable::RenderForeground(param_1,&local_50);
  fVar4 = *(float *)(param_1 + 0x388);
                    /* catch() { ... } // from try @ 00b2e1a8 with catch @ 00b2ed48 */
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b2e1bc with catch @ 00b2ed50 */
                    /* catch() { ... } // from try @ 00b2e1d0 with catch @ 00b2ed58 */
  fVar6 = (local_58 - local_60) * 0.5;
  GetScreenRect();
  lVar3 = 0x20;
  pfVar2 = (float *)(*(long *)(param_1 + 0x250) + 0xc);
  fVar5 = (local_64 - local_6c) * 0.5;
  do {
    lVar3 = lVar3 + -1;
                    /* catch() { ... } // from try @ 00b2e200 with catch @ 00b2eda0 */
                    /* catch() { ... } // from try @ 00b2e218 with catch @ 00b2eda8 */
    pfVar2[-1] = fVar6 + (1.0 / fVar4) * (pfVar2[-1] - fVar6);
    *pfVar2 = fVar5 + (1.0 / fVar4) * (*pfVar2 - fVar5);
    pfVar2 = pfVar2 + 0x10a;
  } while (lVar3 != 0);
  if (lVar1 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00b2e22c with catch @ 00b2ede0 */
  __stack_chk_fail();
}

