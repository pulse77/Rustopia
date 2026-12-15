/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_NightSnow::Render(CL_Vec2<float>, float) */

void __thiscall
Background_NightSnow::Render(float param_1,Background_NightSnow *this,float *param_3)

{
  long lVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  CL_Rectf aCStack_a0 [16];
  CL_Rectf aCStack_90 [16];
  float local_80;
  float fStack_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_90,0x1a1312ff);
  if (0.1 < param_1) {
    fVar8 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
    fVar7 = fVar8 * 0.001953125;
    fVar4 = (float)(int)(*param_3 * -0.2 * *(float *)(this + 0x28));
    do {
      fVar5 = fVar4;
      fVar4 = fVar7 * 512.0 + fVar5;
    } while (fVar4 < 0.0);
    if (fVar5 <= fVar8) {
      do {
        local_80 = fVar7;
        fStack_7c = fVar7;
        Surface::BlitScaled(fVar5,fVar3 + 2.0 + fVar7 * -46.0,0,*(undefined8 *)(this + 0x110),
                            &local_80,4,0x463228ff,0);
        fVar5 = fVar7 * 512.0 + fVar5;
      } while (fVar5 <= fVar8);
    }
    lVar2 = GetWorldRenderer();
    ParticleSystem::GetImageSurface((ParticleSystem *)(lVar2 + 200));
    fVar7 = *param_3;
    fVar5 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
    fVar8 = *(float *)(this + 0x28);
    fVar9 = fVar5 * 0.001953125;
    fVar4 = (float)(int)(fVar7 * -0.4 * fVar8);
    do {
      fVar6 = fVar4;
      fVar4 = fVar9 * 512.0 + fVar6;
    } while (fVar4 < 0.0);
    if (fVar6 <= fVar5) {
      do {
        local_80 = fVar9;
        fStack_7c = fVar9;
        Surface::BlitScaled(fVar6,fVar3 + 2.0 + fVar9 * 60.0,0,*(long *)(this + 0x110) + 0x60,
                            &local_80,4,0x463228ff,0);
        fVar6 = fVar9 * 512.0 + fVar6;
      } while (fVar6 <= fVar5);
      fVar7 = *param_3;
      fVar5 = *(float *)(this + 0x20);
      fVar3 = *(float *)(this + 0x24);
      fVar8 = *(float *)(this + 0x28);
    }
    fVar9 = fVar5 * 0.001953125;
                    /* try { // try from 00b0c3a0 to 00c0c3af has its CatchHandler @ 00b0d8e4 */
    fVar4 = (float)(int)(fVar7 * -0.6 * fVar8);
    do {
      fVar7 = fVar4;
      fVar4 = fVar9 * 512.0 + fVar7;
                    /* try { // try from 00b0c3b0 to 00c0c3c3 has its CatchHandler @ 00b0ce64 */
    } while (fVar4 < 0.0);
    if (fVar7 <= fVar5) {
      do {
        local_80 = fVar9;
        fStack_7c = fVar9;
                    /* try { // try from 00b0c3e0 to 00c0c4f3 has its CatchHandler @ 00b0ce5c */
        Surface::BlitScaled(fVar7,fVar3 + 2.0,0,*(long *)(this + 0x110) + 0xc0,&local_80,4,
                            0x463228ff,0);
        fVar7 = fVar9 * 512.0 + fVar7;
      } while (fVar7 <= fVar5);
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_a0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
  if (lVar1 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
