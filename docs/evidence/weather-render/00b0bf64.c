
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_NightSnow::DrawCloud(int, CL_Vec2<float>) */

void __thiscall
Background_NightSnow::DrawCloud(Background_NightSnow *this,int param_1,float *param_3)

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
  local_58 = ___stack_chk_guard;
  fVar4 = *(float *)(this + 0x20);
  fVar5 = fVar4 * 0.001953125;
  fVar2 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28) -
                      fVar5 * *(float *)(this + 0x118));
  do {
    fVar3 = fVar2;
    fVar2 = fVar5 * 512.0 + fVar3;
  } while (fVar2 < 0.0);
  if (fVar3 <= fVar4) {
    do {
      local_60 = fVar5;
      fStack_5c = fVar5;
      Surface::BlitScaled(fVar3,fVar5 * -20.0,0,this + 0xb0,&local_60,0,0xffffffff,0);
      fVar3 = fVar5 * 512.0 + fVar3;
    } while (fVar3 <= fVar4);
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

