
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::DrawTilingSkyscrapers(CL_Vec2<float>) */

void __thiscall Background_Surgery::DrawTilingSkyscrapers(Background_Surgery *this,float *param_2)

{
  long lVar1;
  float fVar2;
  float fVar3;
  undefined4 uVar4;
  float fVar5;
  float fVar6;
  float local_60;
  float fStack_5c;
  long local_58;
  
  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  fVar3 = (float)*(int *)(*(long *)(this + 0xb8) + 0x28);
  fVar6 = *(float *)(this + 0x20) / fVar3;
  fVar3 = fVar3 * fVar6;
  fVar2 = (float)(int)(*param_2 * -0.1 * *(float *)(this + 0x28));
  do {
    fVar5 = fVar2;
    fVar2 = fVar3 + fVar5;
  } while (fVar3 + fVar5 < 0.0);
  if (fVar5 <= *(float *)(this + 0x20)) {
    uVar4 = *(undefined4 *)(this + 0x24);
    local_60 = fVar6;
    fStack_5c = fVar6;
    Surface::BlitScaled(fVar5,uVar4,0,*(long *)(this + 0xb8),&local_60,4,0xffffffff,0);
    fVar5 = fVar3 + fVar5;
    if (fVar5 <= *(float *)(this + 0x20)) {
      do {
        local_60 = fVar6;
        fStack_5c = fVar6;
        Surface::BlitScaled(fVar5,uVar4,0,*(undefined8 *)(this + 0xb8),&local_60,4,0xffffffff,0);
        fVar5 = fVar3 + fVar5;
      } while (fVar5 <= *(float *)(this + 0x20));
    }
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

