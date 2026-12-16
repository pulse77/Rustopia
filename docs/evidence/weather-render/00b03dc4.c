/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Spooky::Render(CL_Vec2<float>, float) */

void __thiscall Background_Spooky::Render(float param_1,Background_Spooky *this,float *param_3)

{
  long lVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float local_c0;
  float local_bc;
  CL_Rectf aCStack_b8 [16];
  float local_a8;
  float local_a4;
  float local_a0;
  float local_9c;
  float local_98;
  float fStack_94;
  float local_90;
  float fStack_8c;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  local_88 = *(float *)(this + 0x20) * 0.03125;
  fStack_84 = *(float *)(this + 0x24) / 28.0;
  Surface::BlitScaled(0,0xc1200000,0,this + 0x118,&local_88,0,0xffffffff,0);
  if (0.1 < param_1) {
    local_90 = (*(float *)(this + 0x20) * 0.00390625) / 2.5;
    fStack_8c = local_90;
    Surface::BlitScaled(0,*(float *)(this + 0x24) * 0.05,0,this + 0x178,&local_90,0,0xffffffff,0);
    fVar3 = *param_3;
    fVar8 = *(float *)(this + 0x20);
    fVar4 = *(float *)(this + 0x28);
    fVar7 = fVar8 * 0.001953125;
    fVar5 = (float)(int)(fVar3 * -0.2 * fVar4 - fVar7 * *(float *)(this + 0xa8));
    do {
      fVar6 = fVar5;
      fVar5 = fVar7 * 512.0 + fVar6;
    } while (fVar5 < 0.0);
    if (fVar6 <= fVar8) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar6,fVar7 * -20.0,0,*(undefined8 *)(this + 0xa0),&local_80,0,
                            0xc8ffb4ff,0);
        fVar6 = fVar7 * 512.0 + fVar6;
      } while (fVar6 <= fVar8);
      fVar3 = *param_3;
      fVar8 = *(float *)(this + 0x20);
      fVar4 = *(float *)(this + 0x28);
    }
    fVar7 = fVar8 * 0.001953125;
    fVar5 = (float)(int)(fVar3 * -0.4 * fVar4 - fVar7 * *(float *)(this + 0xac));
    do {
      fVar3 = fVar5;
      fVar5 = fVar7 * 512.0 + fVar3;
    } while (fVar5 < 0.0);
    if (fVar3 <= fVar8) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar3,fVar7 * -20.0,0,*(long *)(this + 0xa0) + 0x60,&local_80,0,
                            0xc8ffb4ff,0);
        fVar3 = fVar7 * 512.0 + fVar3;
      } while (fVar3 <= fVar8);
    }
    lVar2 = 0;
    do {
      SpookyBat::Render((SpookyBat *)(*(long *)(this + 0x298) + lVar2));
      lVar2 = lVar2 + 0x28;
    } while (lVar2 != 2000);
    local_98 = (*(float *)(this + 0x20) * 0.00390625) / 3.0;
    fStack_94 = local_98;
    Surface::BlitScaled(local_98 * (*param_3 * -0.03 + 128.0),*(float *)(this + 0x24) * 0.75,0,
                        this + 0xb8,&local_98,4,0xffffffff,0);
    local_a0 = *param_3;
    local_9c = param_3[1];
    DrawFence(this,0,&local_a0);
    local_a8 = *param_3;
    local_a4 = param_3[1];
    DrawFence(this,1,&local_a8);
    fVar4 = *(float *)(this + 0x20);
    fVar3 = fVar4 * 0.001953125;
    fVar5 = (float)(int)(*param_3 * -0.6 * *(float *)(this + 0x28) - fVar3 * *(float *)(this + 0xb0)
                        );
    do {
      fVar7 = fVar5;
      fVar5 = fVar3 * 512.0 + fVar7;
    } while (fVar5 < 0.0);
    if (fVar7 <= fVar4) {
      do {
        local_80 = fVar3;
        fStack_7c = fVar3;
        Surface::BlitScaled(fVar7,fVar3 * -20.0,0,*(long *)(this + 0xa0) + 0xc0,&local_80,0,
                            0xc8ffb4ff,0);
        fVar7 = fVar3 * 512.0 + fVar7;
      } while (fVar7 <= fVar4);
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_b8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
    if (*(float *)(this + 0xb4) <= 0.0) {
      fVar5 = (float)RandomRangeFloat(2.0,40.0);
      *(float *)(this + 0xb4) = fVar5 + *(float *)(this + 0xb4);
      local_c0 = *param_3;
      local_bc = param_3[1];
      LaunchBats(this,&local_c0);
    }
  }
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
