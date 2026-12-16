/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Growch::Render(CL_Vec2<float>, float) */

void __thiscall Background_Growch::Render(float param_1,Background_Growch *this,float *param_3)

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
  CL_Rectf aCStack_98 [16];
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  local_88 = *(float *)(this + 0x20) * 0.125;
  fStack_84 = *(float *)(this + 0x24) * 0.015625;
  Surface::BlitScaled(0,0,0,this + 0xb8,&local_88,0,0xffffffff,0);
  if (0.1 < param_1) {
    fVar3 = *param_3;
    fVar9 = *(float *)(this + 0x20);
    fVar5 = *(float *)(this + 0x24);
    fVar4 = *(float *)(this + 0x28);
    fVar8 = fVar9 * 0.001953125;
    fVar6 = (float)(int)(fVar3 * -0.2 * fVar4);
    do {
      fVar7 = fVar6;
      fVar6 = fVar8 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    if (fVar7 <= fVar9) {
      do {
        local_80 = fVar8;
        fStack_7c = fVar8;
                    /* catch() { ... } // from try @ 00b07d48 with catch @ 00b083b8 */
        Surface::BlitScaled(fVar7,fVar5 + 2.0 + fVar8 * -46.0,0,*(undefined8 *)(this + 0x118),
                            &local_80,4,0xffffffff,0);
        fVar7 = fVar8 * 512.0 + fVar7;
      } while (fVar7 <= fVar9);
      fVar3 = *param_3;
      fVar9 = *(float *)(this + 0x20);
      fVar4 = *(float *)(this + 0x28);
    }
    fVar5 = fVar9 * 0.001953125;
                    /* catch() { ... } // from try @ 00b07e78 with catch @ 00b083f0 */
    fVar6 = (float)(int)(fVar3 * -0.2 * fVar4 - fVar5 * *(float *)(this + 0x128));
    do {
      fVar8 = fVar6;
      fVar6 = fVar5 * 512.0 + fVar8;
    } while (fVar6 < 0.0);
    if (fVar8 <= fVar9) {
      do {
                    /* catch() { ... } // from try @ 00b07fc4 with catch @ 00b08428 */
        local_80 = fVar5;
        fStack_7c = fVar5;
        Surface::BlitScaled(fVar8,fVar5 * -20.0,0,*(undefined8 *)(this + 0xb0),&local_80,0,
                            0xffffffff,0);
        fVar8 = fVar5 * 512.0 + fVar8;
      } while (fVar8 <= fVar9);
      fVar3 = *param_3;
      fVar9 = *(float *)(this + 0x20);
      fVar4 = *(float *)(this + 0x28);
                    /* catch() { ... } // from try @ 00b08070 with catch @ 00b08460 */
    }
    fVar5 = fVar9 * 0.001953125;
    fVar6 = (float)(int)(fVar3 * -0.4 * fVar4 - fVar5 * *(float *)(this + 300));
    do {
      fVar3 = fVar6;
      fVar6 = fVar5 * 512.0 + fVar3;
                    /* catch() { ... } // from try @ 00b07c7c with catch @ 00b08498 */
    } while (fVar6 < 0.0);
                    /* catch() { ... } // from try @ 00b07c8c with catch @ 00b084a0 */
    if (fVar3 <= fVar9) {
      do {
        local_80 = fVar5;
        fStack_7c = fVar5;
        Surface::BlitScaled(fVar3,fVar5 * -20.0,0,*(long *)(this + 0xb0) + 0x60,&local_80,0,
                            0xffffffff,0);
        fVar3 = fVar5 * 512.0 + fVar3;
      } while (fVar3 <= fVar9);
    }
    lVar2 = GetWorldRenderer();
    ParticleSystem::GetImageSurface((ParticleSystem *)(lVar2 + 200));
    fVar4 = *param_3;
    fVar9 = *(float *)(this + 0x20);
    fVar3 = *(float *)(this + 0x24);
                    /* catch() { ... } // from try @ 00b07cec with catch @ 00b084fc */
    fVar5 = *(float *)(this + 0x28);
                    /* catch() { ... } // from try @ 00b07cfc with catch @ 00b08504 */
    fVar8 = fVar9 * 0.001953125;
    fVar6 = (float)(int)(fVar4 * -0.4 * fVar5);
    do {
      fVar7 = fVar6;
      fVar6 = fVar8 * 512.0 + fVar7;
    } while (fVar6 < 0.0);
    if (fVar7 <= fVar9) {
      do {
                    /* catch() { ... } // from try @ 00b07d30 with catch @ 00b0854c */
                    /* catch() { ... } // from try @ 00b07d70 with catch @ 00b08554 */
        local_80 = fVar8;
        fStack_7c = fVar8;
        Surface::BlitScaled(fVar7,fVar3 + 2.0 + fVar8 * 60.0,0,*(long *)(this + 0x118) + 0x60,
                            &local_80,4,0xffffffff,0);
                    /* try { // try from 00b08578 to 00c08583 has its CatchHandler @ 00b087fc */
        fVar7 = fVar8 * 512.0 + fVar7;
      } while (fVar7 <= fVar9);
      fVar4 = *param_3;
      fVar9 = *(float *)(this + 0x20);
      fVar3 = *(float *)(this + 0x24);
      fVar5 = *(float *)(this + 0x28);
    }
    fVar8 = fVar9 * 0.001953125;
    fVar6 = (float)(int)(fVar4 * -0.6 * fVar5);
    do {
                    /* try { // try from 00b085b0 to 00c085df has its CatchHandler @ 00b085e4 */
      fVar4 = fVar6;
      fVar6 = fVar8 * 512.0 + fVar4;
    } while (fVar6 < 0.0);
    if (fVar4 <= fVar9) {
      do {
                    /* try { // try from 00b085e0 to 00c087ff has its CatchHandler @ 00b07c14 */
                    /* catch() { ... } // from try @ 00b085b0 with catch @ 00b085e4 */
        local_80 = fVar8;
        fStack_7c = fVar8;
                    /* catch() { ... } // from try @ 00b07e64 with catch @ 00b085e8 */
                    /* catch() { ... } // from try @ 00b07fb0 with catch @ 00b085f0 */
                    /* catch() { ... } // from try @ 00b0805c with catch @ 00b085f8 */
        Surface::BlitScaled(fVar4,fVar3 + 2.0,0,*(long *)(this + 0x118) + 0xc0,&local_80,4,
                            0xffffffff,0);
                    /* catch() { ... } // from try @ 00b07eb0 with catch @ 00b08600 */
        fVar4 = fVar8 * 512.0 + fVar4;
                    /* catch() { ... } // from try @ 00b07ec4 with catch @ 00b08608 */
      } while (fVar4 <= fVar9);
    }
                    /* catch() { ... } // from try @ 00b07ed4 with catch @ 00b08610 */
                    /* catch() { ... } // from try @ 00b07ee8 with catch @ 00b08618 */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_98,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b07de4 with catch @ 00b08660 */
                    /* catch() { ... } // from try @ 00b07f4c with catch @ 00b08664 */
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
                    /* catch() { ... } // from try @ 00b07f60 with catch @ 00b0866c */
                    /* catch() { ... } // from try @ 00b07f70 with catch @ 00b08674 */
  if (lVar1 == local_78) {
                    /* catch() { ... } // from try @ 00b07f84 with catch @ 00b0867c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
