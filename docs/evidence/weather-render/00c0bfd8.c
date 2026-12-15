
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Treasure::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Treasure::DrawHill(Background_Treasure *this,int param_1,float *param_3)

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
  fVar6 = *(float *)(this + 0x20);
  fVar4 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  fVar5 = fVar4 + -1024.0;
  if (param_1 != 2) {
    fVar5 = fVar4;
  }
  fVar3 = 1032.0;
  if (param_1 != 1) {
    fVar3 = *(float *)(&DAT_0112e238 + (ulong)(param_1 == 2) * 4);
  }
  fVar7 = fVar6 / fVar3;
  fVar4 = fVar4 + 1024.0;
  if (param_1 != 1) {
    fVar4 = fVar5;
  }
  do {
    fVar5 = fVar4;
    fVar4 = fVar3 * fVar7 + fVar5;
  } while (fVar4 < 0.0);
  fVar4 = *(float *)(this + 0x24) + 2.0;
  if (param_1 == 0) {
    fVar4 = fVar4 + fVar7 * -46.0 + 128.0;
  }
  else if (1 < param_1 - 1U) {
    fVar4 = (fVar4 - (float)((2 - param_1) * 0x16) * fVar7) + 1.0;
  }
  uVar1 = 0x28ff00ff;
  if (this[0x9c] == (Background_Treasure)0x0) {
    uVar1 = 0xffffffff;
  }
  if (fVar5 <= fVar6) {
    do {
      local_80 = fVar7;
      fStack_7c = fVar7;
      Surface::BlitScaled(fVar5,fVar4,0,*(long *)(this + 0x128) + (long)param_1 * 0x60,&local_80,4,
                          uVar1,0);
      fVar5 = fVar3 * fVar7 + fVar5;
    } while (fVar5 <= fVar6);
  }
  if (lVar2 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

