
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pagoda::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Pagoda::DrawHill(Background_Pagoda *this,int param_1,float *param_3)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  CL_Rectf aCStack_90 [4];
  float local_8c;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
                    /* try { // try from 00b97f6c to 00c985ef has its CatchHandler @ 00b986bc */
  fVar2 = 0.8;
  if (param_1 != 2) {
    fVar2 = (float)(param_1 + 1) * 0.2;
  }
  fVar5 = *(float *)(this + 0x20);
  fVar6 = fVar5 * 0.001953125;
  fVar2 = (float)(int)-(fVar2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar2;
    fVar2 = fVar6 * 512.0 + fVar4;
  } while (fVar2 < 0.0);
  fVar2 = *(float *)(this + 0x24) + 2.0;
  if (param_1 == 0) {
    fVar3 = -128.0;
  }
  else {
    if (param_1 != 1) {
      if (param_1 != 2) {
        fVar2 = (fVar2 - (float)((2 - param_1) * 0x16) * fVar6) + 1.0;
      }
      goto LAB_00b9801c;
    }
    fVar3 = -0.0;
  }
  fVar2 = fVar2 + fVar6 * fVar3;
LAB_00b9801c:
  if (fVar4 <= fVar5) {
    do {
      local_80 = fVar6;
      fStack_7c = fVar6;
      Surface::BlitScaled(fVar4,fVar2,0,*(long *)(this + 0x180) + (long)param_1 * 0x60,&local_80,4,
                          0xffffffff,0);
      fVar4 = fVar6 * 512.0 + fVar4;
    } while (fVar4 <= fVar5);
  }
  if (param_1 == 0) {
    GetScreenRect();
    local_8c = fVar2 + -1.0;
    GetScreenRect();
    DrawFilledRect(aCStack_90,0x2a260aff);
  }
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

