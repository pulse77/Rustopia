/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::RenderObject::Render(CL_Vec2<float>) */

void __thiscall
Background_Customizable::RenderObject::Render(RenderObject *this,undefined4 *param_2)

{
  int iVar1;
  long lVar2;
  long lVar3;
  undefined4 uVar4;
  SurfaceAnim *pSVar10;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  undefined4 uVar9;
  SurfaceAnim *pSVar11;
  undefined8 local_80;
  float local_78;
  float fStack_74;
  undefined8 local_70;
  float local_68;
  float fStack_64;
  undefined8 local_60;
  float local_58;
  float fStack_54;
  undefined4 local_50;
  undefined4 local_4c;
  long local_48;

  lVar2 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b0ccf8 with catch @ 00b0d988 */
  local_48 = ___stack_chk_guard;
  if (*(int *)(this + 0x318) < *(int *)(this + 0x314)) {
    local_50 = *param_2;
                    /* catch() { ... } // from try @ 00b0cc98 with catch @ 00b0d9c0 */
    local_4c = param_2[1];
                    /* catch() { ... } // from try @ 00b0ccac with catch @ 00b0d9cc */
    ApplyParallax(this,&local_50);
                    /* catch() { ... } // from try @ 00b0ccb8 with catch @ 00b0d9d4 */
    lVar3 = (long)*(int *)(this + 0x318);
                    /* catch() { ... } // from try @ 00b0cccc with catch @ 00b0d9dc */
    if (this[lVar3 + 0x325] != (RenderObject)0x0) {
                    /* catch() { ... } // from try @ 00b0cce0 with catch @ 00b0d9e4 */
      fVar5 = *(float *)(this + lVar3 * 8 + 0x1b0);
      fVar6 = *(float *)(this + lVar3 * 8 + 0x1b4);
      fVar7 = *(float *)(this + lVar3 * 8 + 0x130);
      fVar8 = *(float *)(this + lVar3 * 8 + 0x134);
      *(float *)(this + 8) = *(float *)(this + 0x1c) + *(float *)(this + 8);
                    /* catch() { ... } // from try @ 00b0cd58 with catch @ 00b0da1c */
      fVar7 = *(float *)(this + 0x310) * fVar5 + fVar7;
                    /* catch() { ... } // from try @ 00b0cd6c with catch @ 00b0da24 */
      fVar8 = *(float *)(this + 0x310) * fVar6 + fVar8;
      *(float *)(this + 0xc) = *(float *)(this + 0x20) + *(float *)(this + 0xc);
                    /* catch() { ... } // from try @ 00b0cd80 with catch @ 00b0da2c */
      ViewPortWrapCheck(this);
      iVar1 = *(int *)(this + 0x40c);
      if (iVar1 == 2) {
        fVar5 = *(float *)(this + 0xc);
                    /* WARNING: Load size is inaccurate */
        pSVar11._0_4_ = *(SurfaceAnim **)(this + 8);
        fVar6 = fVar5;
        if (0.0 < fVar5) {
          fVar6 = fVar5 - *(float *)(this + 0x414);
        }
        pSVar10._0_4_ = pSVar11._0_4_;
        if (fVar6 < *(float *)(this + 0x23c)) {
          while( true ) {
            lVar3 = (long)*(int *)(this + 0x318);
                    /* try { // try from 00b0db1c to 00c0db83 has its CatchHandler @ 00b0db1c
                       catch() { ... } // from try @ 00b0db1c with catch @ 00b0db1c
                       catch() { ... } // from try @ 00b0dba8 with catch @ 00b0db1c
                       catch() { ... } // from try @ 00b0e2a4 with catch @ 00b0db1c */
            local_80._0_4_ = pSVar10._0_4_;
            local_80._4_4_ = fVar5;
            local_78 = fVar7;
            fStack_74 = fVar8;
            SurfaceAnim::BlitScaledAnim
                      (pSVar11._0_4_,fVar6,*(undefined4 *)(this + 0x388),*(undefined8 *)this,
                       *(undefined4 *)(this + lVar3 * 8 + 0x248),
                       *(undefined4 *)(this + lVar3 * 8 + 0x24c),&local_78,
                       *(undefined4 *)(this + 0x3f0),*(undefined4 *)(this + 0x3ec),&local_80,
                       this[lVar3 + 0x38c],this[lVar3 + 0x39c],0,
                       *(undefined4 *)(this + lVar3 * 4 + 0x3ac));
            fVar6 = fVar6 + *(float *)(this + 0x414);
            if (*(float *)(this + 0x23c) <= fVar6) break;
                    /* WARNING: Load size is inaccurate */
            fVar5 = *(float *)(this + 0xc);
            pSVar10._0_4_ = *(SurfaceAnim **)(this + 8);
          }
        }
      }
      else if (iVar1 == 1) {
                    /* WARNING: Load size is inaccurate */
        pSVar11._0_4_ = *(SurfaceAnim **)(this + 8);
        uVar9 = *(undefined4 *)(this + 0xc);
        pSVar10._0_4_ = pSVar11._0_4_;
        if (0.0 < (float)pSVar11._0_4_) {
          pSVar10._0_4_ = (SurfaceAnim *)((float)pSVar11._0_4_ - *(float *)(this + 0x410));
        }
                    /* try { // try from 00b0db84 to 00c0db97 has its CatchHandler @ 00b0e74c */
        uVar4 = uVar9;
        if ((float)pSVar10._0_4_ < *(float *)(this + 0x234)) {
          while( true ) {
                    /* try { // try from 00b0db98 to 00c0dba7 has its CatchHandler @ 00b0e754 */
            lVar3 = (long)*(int *)(this + 0x318);
                    /* try { // try from 00b0dba8 to 00c0de57 has its CatchHandler @ 00b0db1c */
            local_70._0_4_ = pSVar11._0_4_;
            local_70._4_4_ = uVar4;
            local_68 = fVar7;
            fStack_64 = fVar8;
            SurfaceAnim::BlitScaledAnim
                      (pSVar10._0_4_,uVar9,*(undefined4 *)(this + 0x388),*(undefined8 *)this,
                       *(undefined4 *)(this + lVar3 * 8 + 0x248),
                       *(undefined4 *)(this + lVar3 * 8 + 0x24c),&local_68,
                       *(undefined4 *)(this + 0x3f0),*(undefined4 *)(this + 0x3ec),&local_70,
                       this[lVar3 + 0x38c],this[lVar3 + 0x39c],0,
                       *(undefined4 *)(this + lVar3 * 4 + 0x3ac));
            pSVar10._0_4_ = (SurfaceAnim *)((float)pSVar10._0_4_ + *(float *)(this + 0x410));
            if (*(float *)(this + 0x234) <= (float)pSVar10._0_4_) break;
                    /* WARNING: Load size is inaccurate */
            pSVar11._0_4_ = *(SurfaceAnim **)(this + 8);
            uVar4 = *(undefined4 *)(this + 0xc);
          }
        }
      }
      else if (iVar1 == 0) {
        lVar3 = (long)*(int *)(this + 0x318);
                    /* WARNING: Load size is inaccurate */
        local_60._0_4_ = *(SurfaceAnim **)(this + 8);
        local_60._4_4_ = *(undefined4 *)(this + 0xc);
        local_58 = fVar7;
        fStack_54 = fVar8;
        SurfaceAnim::BlitScaledAnim
                  ((SurfaceAnim *)local_60,local_60._4_4_,*(undefined4 *)(this + 0x388),
                   *(undefined8 *)this,*(undefined4 *)(this + lVar3 * 8 + 0x248),
                   *(undefined4 *)(this + lVar3 * 8 + 0x24c),&local_58,*(undefined4 *)(this + 0x3f0)
                   ,*(undefined4 *)(this + 0x3ec),&local_60,this[lVar3 + 0x38c],this[lVar3 + 0x39c],
                   0,*(undefined4 *)(this + lVar3 * 4 + 0x3ac));
      }
    }
  }
  if (lVar2 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
