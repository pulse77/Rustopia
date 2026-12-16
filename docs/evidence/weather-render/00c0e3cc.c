
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::DrawBushes(CL_Vec2<float>) */

void __thiscall Background_Surgery::DrawBushes(Background_Surgery *this,float *param_2)

{
  long lVar1;
  float fVar2;
  undefined4 uVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_60;
  float fStack_5c;
  long local_58;
  
  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  fVar2 = (float)*(int *)(*(long *)(this + 200) + 0x28);
  fVar5 = *(float *)(this + 0x20) / fVar2;
  fVar6 = fVar2 * 0.6 * fVar5;
  fVar2 = (float)(int)(*param_2 * -0.1 * *(float *)(this + 0x28));
  do {
    fVar4 = fVar2;
    fVar2 = fVar6 + fVar4;
  } while (fVar6 + fVar4 < 0.0);
  if (fVar4 <= *(float *)(this + 0x20)) {
    uVar3 = *(undefined4 *)(this + 0x24);
    local_60 = fVar5;
    fStack_5c = fVar5;
    Surface::BlitScaled(fVar4,uVar3,0,*(long *)(this + 200),&local_60,4,0xffffffff,0);
    fVar4 = fVar6 + fVar4;
    if (fVar4 <= *(float *)(this + 0x20)) {
      do {
        local_60 = fVar5;
        fStack_5c = fVar5;
        Surface::BlitScaled(fVar4,uVar3,0,*(undefined8 *)(this + 200),&local_60,4,0xffffffff,0);
        fVar4 = fVar6 + fVar4;
      } while (fVar4 <= *(float *)(this + 0x20));
    }
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

