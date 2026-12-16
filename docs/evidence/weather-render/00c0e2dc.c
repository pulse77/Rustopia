
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::DrawHospital(int, CL_Vec2<float>) */

void __thiscall
Background_Surgery::DrawHospital(Background_Surgery *this,int param_1,float *param_3)

{
  long lVar1;
  long lVar2;
  float *pfVar3;
  float fVar4;
  float fVar5;
  float local_38;
  float fStack_34;
  float local_30;
  float local_2c;
  long local_28;
  
  lVar1 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  fVar4 = *(float *)(this + 0x20);
  lVar2 = *(long *)(this + 0xc0) + (long)param_1 * 0x60;
  fVar5 = fVar4 / (float)*(int *)(lVar2 + 0x28);
  if (param_1 == 0) {
    fVar4 = fVar4 * -0.09 - *param_3 * 0.5 * *(float *)(this + 0x28) * 0.5;
    pfVar3 = &local_30;
    local_30 = fVar5;
    local_2c = fVar5;
  }
  else {
    fVar4 = fVar4 * 0.27 + *param_3 * -0.3 * *(float *)(this + 0x28) * 0.5;
    pfVar3 = &local_38;
    local_38 = fVar5;
    fStack_34 = fVar5;
  }
  Surface::BlitScaled(fVar4,*(undefined4 *)(this + 0x24),0,lVar2,pfVar3,4,0xffffffff,0);
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

