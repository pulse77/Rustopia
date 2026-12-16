/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Default::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Default::Render(undefined8 param_1,Background_Default *this,float *param_3)

{
  undefined4 uVar1;
  undefined4 uVar2;
  long lVar3;
  CL_Rectf *pCVar4;
  long lVar5;
  uint uVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  CL_Rectf aCStack_f0 [16];
  float local_e0;
  float local_dc;
  float local_d8;
  float local_d4;
  float local_d0;
  float local_cc;
  float local_c8;
  float local_c4;
  undefined8 local_c0;
  float local_b8;
  float fStack_b4;
  CL_Rectf aCStack_b0 [16];
  CL_Rectf aCStack_a0 [16];
  float local_90;
  float fStack_8c;
  long local_88;

  lVar3 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afae58 with catch @ 00afdee8 */
                    /* catch() { ... } // from try @ 00afae88 with catch @ 00afdef0 */
  local_88 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afaf1c with catch @ 00afdf28 */
  if (this[0x9c] == (Background_Default)0x0) {
    GetScreenRect();
    pCVar4 = aCStack_b0;
                    /* try { // try from 00afdf54 to 00bfdf5f has its CatchHandler @ 00aff258 */
    uVar6 = 0xf2d760ff;
  }
  else {
                    /* catch() { ... } // from try @ 00afaf5c with catch @ 00afdf30 */
    GetScreenRect();
    pCVar4 = aCStack_a0;
    uVar6 = 0xf28224ff;
  }
  DrawFilledRect(pCVar4,uVar6);
  if (0.1 < (float)param_1) {
                    /* try { // try from 00afdf8c to 00bfdfbb has its CatchHandler @ 00afdfc0 */
    local_b8 = (*(float *)(this + 0x20) / 161.0) / 6.0;
                    /* catch() { ... } // from try @ 00afdf8c with catch @ 00afdfc0 */
    local_c0 = 0;
    fStack_b4 = local_b8;
                    /* catch() { ... } // from try @ 00afb040 with catch @ 00afdfc4 */
                    /* catch() { ... } // from try @ 00afb054 with catch @ 00afdfcc */
    SurfaceAnim::BlitScaledAnim
              ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.7),*(float *)(this + 0x24) * 0.1,0,
               this + 0xa8,0,0,&local_b8,0,0xffffffff,&local_c0,0,0,0,0);
                    /* catch() { ... } // from try @ 00afb068 with catch @ 00afdfd4 */
    Background_Clouds::SortClouds(*(Background_Clouds **)(this + 0xa0));
                    /* catch() { ... } // from try @ 00afb07c with catch @ 00afdfdc */
    local_c8 = *param_3;
                    /* catch() { ... } // from try @ 00afb090 with catch @ 00afdfe4 */
    local_c4 = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0,0x3e4ccccd,*(long **)(this + 0xa0),&local_c8);
    local_d0 = *param_3;
    fVar10 = *(float *)(this + 0x20);
    fVar7 = *(float *)(this + 0x24);
    fVar11 = fVar10 * 0.001953125;
                    /* catch() { ... } // from try @ 00afb0f8 with catch @ 00afe04c */
    uVar2 = 0x28ff00ff;
    fVar8 = (float)(int)-(local_d0 * 0.2 * *(float *)(this + 0x28));
    do {
                    /* catch() { ... } // from try @ 00afb128 with catch @ 00afe054 */
      fVar9 = fVar8;
      fVar8 = fVar11 * 512.0 + fVar9;
    } while (fVar8 < 0.0);
    uVar1 = uVar2;
    if (this[0x9c] == (Background_Default)0x0) {
      uVar1 = 0xffffffff;
    }
    if (fVar9 <= fVar10) {
                    /* catch() { ... } // from try @ 00afb1bc with catch @ 00afe08c */
                    /* catch() { ... } // from try @ 00afb1fc with catch @ 00afe094 */
      do {
        local_90 = fVar11;
        fStack_8c = fVar11;
                    /* try { // try from 00afe0b8 to 00bfe0c3 has its CatchHandler @ 00aff25c */
        Surface::BlitScaled(fVar9,fVar7 + 2.0 + fVar11 * -46.0,0,*(undefined8 *)(this + 0x118),
                            &local_90,4,uVar1,0);
        fVar9 = fVar11 * 512.0 + fVar9;
      } while (fVar9 <= fVar10);
      local_d0 = *param_3;
    }
                    /* try { // try from 00afe0f0 to 00bfe11f has its CatchHandler @ 00afe124 */
    local_cc = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3e4ccccd,0x3ecccccd,*(long **)(this + 0xa0),&local_d0);
    local_d8 = *param_3;
    fVar10 = *(float *)(this + 0x20);
    fVar7 = *(float *)(this + 0x24);
                    /* catch() { ... } // from try @ 00afe0f0 with catch @ 00afe124 */
    fVar11 = fVar10 * 0.001953125;
                    /* catch() { ... } // from try @ 00afb3c8 with catch @ 00afe128 */
    fVar8 = (float)(int)-(local_d8 * 0.4 * *(float *)(this + 0x28));
    do {
      fVar9 = fVar8;
      fVar8 = fVar11 * 512.0 + fVar9;
    } while (fVar8 < 0.0);
    uVar1 = uVar2;
    if (this[0x9c] == (Background_Default)0x0) {
      uVar1 = 0xffffffff;
    }
    if (fVar9 <= fVar10) {
                    /* catch() { ... } // from try @ 00afb8dc with catch @ 00afe160 */
                    /* catch() { ... } // from try @ 00afb5cc with catch @ 00afe168 */
      do {
        local_90 = fVar11;
        fStack_8c = fVar11;
                    /* catch() { ... } // from try @ 00afb8f0 with catch @ 00afe1a0 */
        Surface::BlitScaled(fVar9,fVar7 + 2.0 + fVar11 * 60.0,0,*(long *)(this + 0x118) + 0x60,
                            &local_90,4,uVar1,0);
                    /* catch() { ... } // from try @ 00afb7dc with catch @ 00afe1a8 */
        fVar9 = fVar11 * 512.0 + fVar9;
      } while (fVar9 <= fVar10);
      local_d8 = *param_3;
    }
    local_d4 = param_3[1];
                    /* catch() { ... } // from try @ 00afb908 with catch @ 00afe1e0 */
                    /* catch() { ... } // from try @ 00afb910 with catch @ 00afe1e8 */
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3ecccccd,0x3f19999a,*(long **)(this + 0xa0),&local_d8);
    local_e0 = *param_3;
    fVar10 = *(float *)(this + 0x20);
    fVar7 = *(float *)(this + 0x24);
    fVar11 = fVar10 * 0.001953125;
    fVar8 = (float)(int)-(local_e0 * 0.6 * *(float *)(this + 0x28));
    do {
      fVar9 = fVar8;
      fVar8 = fVar11 * 512.0 + fVar9;
    } while (fVar8 < 0.0);
                    /* catch() { ... } // from try @ 00afb9c8 with catch @ 00afe230 */
                    /* catch() { ... } // from try @ 00afb9fc with catch @ 00afe238 */
    if (this[0x9c] == (Background_Default)0x0) {
      uVar2 = 0xffffffff;
    }
    if (fVar9 <= fVar10) {
      do {
                    /* try { // try from 00afe25c to 00bfe267 has its CatchHandler @ 00aff260 */
        local_90 = fVar11;
        fStack_8c = fVar11;
        Surface::BlitScaled(fVar9,fVar7 + 2.0,0,*(long *)(this + 0x118) + 0xc0,&local_90,4,uVar2,0);
        fVar9 = fVar11 * 512.0 + fVar9;
      } while (fVar9 <= fVar10);
      local_e0 = *param_3;
    }
                    /* try { // try from 00afe294 to 00bfe2c3 has its CatchHandler @ 00afe2c8 */
    local_dc = param_3[1];
    (**(code **)(**(long **)(this + 0xa0) + 0x10))
              (param_1,0x3f19999a,0x3f800000,*(long **)(this + 0xa0),&local_e0);
                    /* catch() { ... } // from try @ 00afe294 with catch @ 00afe2c8 */
                    /* catch() { ... } // from try @ 00afbb18 with catch @ 00afe2cc */
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
                    /* catch() { ... } // from try @ 00afbb2c with catch @ 00afe2d4 */
      GetScreenRect();
                    /* catch() { ... } // from try @ 00afbb3c with catch @ 00afe2dc */
                    /* catch() { ... } // from try @ 00afbb50 with catch @ 00afe2e4 */
      DrawFilledRect(aCStack_f0,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar5 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar5 + 0x308) / -1000.0;
    }
  }
  if (lVar3 == local_88) {
                    /* catch() { ... } // from try @ 00afbbd4 with catch @ 00afe32c */
                    /* catch() { ... } // from try @ 00afbc0c with catch @ 00afe334 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
