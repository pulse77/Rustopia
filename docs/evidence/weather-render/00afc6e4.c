
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Night::DrawHill(Background_Night *this,int param_1,float *param_3)

{
  undefined4 uVar1;
  undefined4 uVar2;
  long lVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float local_90;
  float fStack_8c;
  long local_88;
  
  lVar3 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  fVar7 = *(float *)(this + 0x20);
  fVar8 = fVar7 * 0.001953125;
  fVar5 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar6 = fVar5;
    fVar5 = fVar8 * 512.0 + fVar6;
  } while (fVar5 < 0.0);
  fVar5 = *(float *)(this + 0x24) + 2.0;
  if (param_1 != 2) {
    if (param_1 == 1) {
      fVar4 = 60.0;
    }
    else {
      if (param_1 != 0) {
        fVar5 = (fVar5 - (float)((2 - param_1) * 0x16) * fVar8) + 1.0;
        goto LAB_00afc7d4;
      }
      fVar4 = -46.0;
    }
    fVar5 = fVar5 + fVar8 * fVar4;
  }
LAB_00afc7d4:
  if (fVar6 <= fVar7) {
    do {
      uVar1 = 0x202000ff;
      if (*(int *)(this + 0x9c) != 0x11) {
        uVar1 = 0xff;
      }
      uVar2 = 0xa2800ff;
      if (*(int *)(this + 0x9c) != 0x10) {
        uVar2 = uVar1;
      }
      local_90 = fVar8;
      fStack_8c = fVar8;
      Surface::BlitScaled(fVar6,fVar5,0,*(long *)(this + 400) + (long)param_1 * 0x60,&local_90,4,
                          uVar2,0);
      fVar6 = fVar8 * 512.0 + fVar6;
    } while (fVar6 <= fVar7);
  }
  if (lVar3 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

