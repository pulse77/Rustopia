
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Spooky::DrawFence(int, CL_Vec2<float>) */

void __thiscall Background_Spooky::DrawFence(Background_Spooky *this,int param_1,float *param_3)

{
  long lVar1;
  uint uVar2;
  Background_Spooky *pBVar3;
  float *pfVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  fVar9 = 0.25;
  if (param_1 != 0) {
    fVar9 = 0.125;
  }
  fVar7 = *(float *)(this + 0x20);
  fVar10 = *(float *)(this + 0x24);
  fVar6 = *(float *)(&DAT_01127668 + (ulong)(param_1 == 1) * 4);
  fVar11 = fVar7 * 0.0009765625;
  fVar5 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar8 = fVar5;
    fVar5 = fVar6 * fVar11 + fVar8;
  } while (fVar5 < 0.0);
  fVar9 = (fVar10 + 2.0) - fVar10 * fVar9;
  if (fVar8 <= fVar7) {
    do {
      if (param_1 == 0) {
        pfVar4 = &local_80;
        pBVar3 = this + 0x1d8;
        local_80 = fVar11;
        fStack_7c = fVar11;
      }
      else {
        pfVar4 = &local_88;
        pBVar3 = this + 0x238;
        local_88 = fVar11;
        fStack_84 = fVar11;
      }
      Surface::BlitScaled(fVar8,fVar9,0,pBVar3,pfVar4,4,0xffffffff,0);
      fVar8 = fVar6 * fVar11 + fVar8;
    } while (fVar8 <= fVar7);
  }
  if (param_1 == 0) {
    uVar2 = 0x90b08ff;
  }
  else {
    uVar2 = 0xc1810ff;
  }
  DrawFilledRect(0.0,fVar9 - fVar11,fVar7,fVar10 - fVar9,uVar2);
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

