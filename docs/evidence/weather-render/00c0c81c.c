
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* TreasureHaze::Render() */

void __thiscall TreasureHaze::Render(TreasureHaze *this)

{
  long lVar1;
  float fVar2;
  SurfaceAnim *pSVar9;
  float fVar3;
  float fVar4;
  float fVar5;
  undefined4 uVar6;
  SurfaceAnim *pSVar10;
  float fVar7;
  float fVar8;
  undefined8 local_88;
  float local_80;
  float fStack_7c;
  float local_70;
  long local_68;
  
  lVar1 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  if (this[0x32] != (TreasureHaze)0x0) {
    GetScreenSize();
    GetScreenSize();
                    /* WARNING: Load size is inaccurate */
    uVar6 = *(undefined4 *)(this + 0x1c);
    fVar7 = local_70 * 0.001953125 * *(float *)(this + 0x2c);
    fVar8 = fVar7 * 512.0;
    for (pSVar9._0_4_ = *(SurfaceAnim **)(this + 0x18); (float)pSVar9._0_4_ < -(fVar7 * 512.0);
        pSVar9._0_4_ = (SurfaceAnim *)(fVar8 + (float)pSVar9._0_4_)) {
    }
    for (; 0.0 < (float)pSVar9._0_4_; pSVar9._0_4_ = (SurfaceAnim *)((float)pSVar9._0_4_ - fVar8)) {
    }
    do {
      pSVar10._0_4_ = pSVar9._0_4_;
      pSVar9._0_4_ = (SurfaceAnim *)(fVar8 + (float)pSVar10._0_4_);
    } while (fVar8 + (float)pSVar10._0_4_ < 0.0);
    if ((float)pSVar10._0_4_ <= local_70) {
      fVar2 = *(float *)this;
      fVar3 = *(float *)(this + 4);
      fVar4 = *(float *)(this + 8);
      fVar5 = *(float *)(this + 0xc);
      do {
        local_88 = 0;
        local_80 = fVar7;
        fStack_7c = fVar7;
        SurfaceAnim::BlitScaledAnim
                  (pSVar10._0_4_,uVar6,0,*(long *)(this + 0x38) + 0xa0,0,0,&local_80,0,
                   (int)(fVar3 * 255.0) * 0x10000 + (int)(fVar2 * 255.0) * 0x100 +
                   (int)(fVar4 * 255.0) * 0x1000000 + (int)(fVar5 * 255.0),&local_88,this[0x30],0,0,
                   0);
        pSVar10._0_4_ = (SurfaceAnim *)(fVar8 + (float)pSVar10._0_4_);
      } while ((float)pSVar10._0_4_ <= local_70);
    }
  }
  if (lVar1 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}

