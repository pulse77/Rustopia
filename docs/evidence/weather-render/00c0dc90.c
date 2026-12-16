/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Surgery::Render(undefined8 param_1,Background_Surgery *this,float *param_3)

{
  long lVar1;
  long lVar2;
  int iVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  undefined4 uVar7;
  float fVar8;
  CL_Rectf aCStack_c8 [16];
  float local_b8;
  float local_b4;
  float local_b0;
  float local_ac;
  float local_a8;
  float fStack_a4;
  float local_a0;
  float fStack_9c;
  float local_98;
  float fStack_94;
  CL_Rectf aCStack_90 [16];
  float local_80;
  float fStack_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00c0dc9c to 00d0dc9f has its CatchHandler @ 00c0dff4 */
                    /* try { // try from 00c0dca0 to 00d0dcbf has its CatchHandler @ 00c0dc30 */
                    /* try { // try from 00c0dcc0 to 00d0dccf has its CatchHandler @ 00c0e008 */
  local_78 = ___stack_chk_guard;
                    /* try { // try from 00c0dcd0 to 00d0dcdf has its CatchHandler @ 00c0e010 */
  GetScreenRect();
  DrawFilledRect(aCStack_90,0xf2d760ff);
  if (0.1 < (float)param_1) {
    GetScreenRect();
    lVar2 = *(long *)(this + 0xa0);
                    /* try { // try from 00c0dd18 to 00d0dddf has its CatchHandler @ 00c0df7c */
    local_a8 = (local_98 - local_a0) / (float)*(int *)(lVar2 + 0x20);
    fStack_a4 = (fStack_94 - fStack_9c) / (float)*(int *)(lVar2 + 0x24);
    Surface::BlitScaled(0,0,0,lVar2,&local_a8,0,0xffffffff,0);
    local_80 = (*(float *)(this + 0x20) * 0.5) / (float)*(int *)(*(long *)(this + 0xb8) + 0x88);
    fStack_7c = local_80;
    Surface::BlitScaled(*(float *)(this + 0x20) * 0.5 +
                        (float)(int)(*param_3 * 0.001 * *(float *)(this + 0x28)),0,0,
                        *(long *)(this + 0xb8) + 0x60,&local_80,5,0xffffffff,0);
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0xa8));
    iVar3 = 0;
    do {
      local_b0 = *param_3;
      fVar4 = (float)iVar3;
      iVar3 = iVar3 + 1;
      local_ac = param_3[1];
                    /* try { // try from 00c0ddf0 to 00d0de13 has its CatchHandler @ 00c0df84 */
      (**(code **)(**(long **)(this + 0xa8) + 0x10))
                (param_1,fVar4 * 0.2,(float)iVar3 * 0.2,*(long **)(this + 0xa8),&local_b0);
    } while (iVar3 != 10);
                    /* try { // try from 00c0de14 to 00d0e0ff has its CatchHandler @ 00c0dc30 */
    fVar5 = (float)*(int *)(*(long *)(this + 0xb8) + 0x28);
    fVar8 = *(float *)(this + 0x20) / fVar5;
    fVar5 = fVar5 * fVar8;
    fVar4 = (float)(int)(*param_3 * -0.1 * *(float *)(this + 0x28));
    do {
      fVar6 = fVar4;
      fVar4 = fVar5 + fVar6;
    } while (fVar4 < 0.0);
    if (fVar6 <= *(float *)(this + 0x20)) {
      uVar7 = *(undefined4 *)(this + 0x24);
      local_80 = fVar8;
      fStack_7c = fVar8;
      Surface::BlitScaled(fVar6,uVar7,0,*(long *)(this + 0xb8),&local_80,4,0xffffffff,0);
      if (fVar4 <= *(float *)(this + 0x20)) {
        do {
          local_80 = fVar8;
          fStack_7c = fVar8;
          Surface::BlitScaled(fVar4,uVar7,0,*(undefined8 *)(this + 0xb8),&local_80,4,0xffffffff,0);
          fVar4 = fVar5 + fVar4;
        } while (fVar4 <= *(float *)(this + 0x20));
      }
    }
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0xb0));
    iVar3 = 0;
    do {
      local_b8 = *param_3;
      fVar4 = (float)iVar3;
      iVar3 = iVar3 + 1;
      local_b4 = param_3[1];
      (**(code **)(**(long **)(this + 0xb0) + 0x10))
                (param_1,fVar4 * 0.2,(float)iVar3 * 0.2,*(long **)(this + 0xb0),&local_b8);
    } while (iVar3 != 10);
    local_80 = *(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xc0) + 0x88);
    fStack_7c = local_80;
    Surface::BlitScaled(*(float *)(this + 0x20) * 0.27 +
                        *param_3 * -0.3 * *(float *)(this + 0x28) * 0.5,*(undefined4 *)(this + 0x24)
                        ,0,*(long *)(this + 0xc0) + 0x60,&local_80,4,0xffffffff,0);
                    /* catch() { ... } // from try @ 00c0dd18 with catch @ 00c0df7c */
                    /* catch() { ... } // from try @ 00c0ddf0 with catch @ 00c0df84 */
    local_80 = *(float *)(this + 0x20) / (float)*(int *)(*(long *)(this + 0xc0) + 0x28);
    fStack_7c = local_80;
    Surface::BlitScaled(*(float *)(this + 0x20) * -0.09 -
                        *param_3 * 0.5 * *(float *)(this + 0x28) * 0.5,*(undefined4 *)(this + 0x24),
                        0,*(long *)(this + 0xc0),&local_80,4,0xffffffff,0);
                    /* catch() { ... } // from try @ 00c0dc9c with catch @ 00c0dff4 */
    fVar4 = (float)*(int *)(*(long *)(this + 200) + 0x28);
    fVar5 = *(float *)(this + 0x20) / fVar4;
    fVar8 = fVar4 * 0.6 * fVar5;
    fVar4 = (float)(int)(*param_3 * -0.1 * *(float *)(this + 0x28));
    do {
                    /* catch() { ... } // from try @ 00c0dcc0 with catch @ 00c0e008 */
      fVar6 = fVar4;
      fVar4 = fVar8 + fVar6;
                    /* catch() { ... } // from try @ 00c0dcd0 with catch @ 00c0e010 */
    } while (fVar4 < 0.0);
    if (fVar6 <= *(float *)(this + 0x20)) {
      uVar7 = *(undefined4 *)(this + 0x24);
      local_80 = fVar5;
      fStack_7c = fVar5;
      Surface::BlitScaled(fVar6,uVar7,0,*(long *)(this + 200),&local_80,4,0xffffffff,0);
      if (fVar4 <= *(float *)(this + 0x20)) {
        do {
          local_80 = fVar5;
          fStack_7c = fVar5;
          Surface::BlitScaled(fVar4,uVar7,0,*(undefined8 *)(this + 200),&local_80,4,0xffffffff,0);
          fVar4 = fVar8 + fVar4;
        } while (fVar4 <= *(float *)(this + 0x20));
      }
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_c8,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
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
