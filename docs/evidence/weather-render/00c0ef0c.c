
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Bountiful::DrawHill(int, CL_Vec2<float>) */

void __thiscall
Background_Bountiful::DrawHill(Background_Bountiful *this,int param_1,float *param_3)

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
  local_78 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00c0ec98 with catch @ 00c0ef64 */
  fVar6 = *(float *)(this + 0x20);
  fVar7 = fVar6 * 0.001953125;
  fVar4 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar5 = fVar4;
    fVar4 = fVar7 * 512.0 + fVar5;
  } while (fVar4 < 0.0);
  fVar4 = *(float *)(this + 0x24) + 2.0;
  if (param_1 != 2) {
                    /* catch() { ... } // from try @ 00c0edd8 with catch @ 00c0efb8 */
    if (param_1 == 1) {
      fVar3 = 60.0;
    }
    else {
      if (param_1 != 0) {
        fVar4 = (fVar4 - (float)((2 - param_1) * 0x16) * fVar7) + 1.0;
        goto LAB_00c0eff8;
      }
      fVar3 = -46.0;
    }
    fVar4 = fVar4 + fVar7 * fVar3;
  }
LAB_00c0eff8:
                    /* catch() { ... } // from try @ 00c0ec1c with catch @ 00c0effc */
  uVar1 = 0x28ff00ff;
  if (this[0x9c] == (Background_Bountiful)0x0) {
    uVar1 = 0xffffffff;
  }
                    /* catch() { ... } // from try @ 00c0ec40 with catch @ 00c0f010 */
  if (fVar5 <= fVar6) {
                    /* catch() { ... } // from try @ 00c0ec50 with catch @ 00c0f018 */
    do {
      local_80 = fVar7;
      fStack_7c = fVar7;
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

