
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::RenderComet(float) */

void __thiscall Background_Night::RenderComet(Background_Night *this,float param_1)

{
  long lVar1;
  undefined4 uVar2;
  long lVar3;
  long lVar4;
  long lVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  SurfaceAnim *pSVar10;
  float fVar9;
  undefined4 local_98;
  undefined4 uStack_94;
  undefined4 local_90;
  undefined4 local_8c;
  undefined8 local_88;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar3 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  fVar6 = *(float *)(this + 0xa0) * 1.8 + 180.0;
  fVar8 = fVar6 + -90.0;
  fVar9 = *(float *)(this + 0x20);
  fVar6 = (fVar6 * 3.1415927) / 180.0;
  if (360.0 <= fVar8) {
    fVar8 = fVar8 + -360.0;
  }
  *(float *)(this + 0xa4) = fVar8;
  fVar8 = cosf(fVar6);
  fVar7 = *(float *)(this + 0x24);
  pSVar10._0_4_ = (SurfaceAnim *)(fVar9 * 0.5 * (fVar8 + 1.0));
                    /* WARNING: Store size is inaccurate */
  *(SurfaceAnim **)(this + 0xa8) = pSVar10._0_4_;
  fVar6 = sinf(fVar6);
  fVar6 = fVar7 / 3.0 + fVar7 * 0.25 * fVar6;
  uVar2 = 0x64ff0aff;
  local_80 = (fVar9 / 161.0) / 20.0;
  fVar8 = 0.0;
  if (*(int *)(this + 0x9c) != 0x10) {
    uVar2 = 0xffff32ff;
  }
  *(float *)(this + 0xac) = fVar6;
  local_88 = 0;
  fStack_7c = local_80;
  SurfaceAnim::BlitScaledAnim
            (pSVar10._0_4_,fVar6,0,this + 0xb0,0,0,&local_80,1,uVar2,&local_88,0,0,0,0);
  lVar4 = 0;
  lVar5 = 0;
  *(undefined4 *)(this + 0x158) = 1;
  do {
    if (*(int *)(*(long *)(this + 0x1f8) + lVar4) == 10) {
      lVar1 = *(long *)(this + 0x1f8) + lVar4;
      local_90 = *(undefined4 *)(lVar1 + 0x10);
      local_8c = *(undefined4 *)(lVar1 + 0x10);
      local_98 = 0;
      uStack_94 = 0;
      SurfaceAnim::BlitRotatedAnim
                (*(undefined4 *)(lVar1 + 4),*(undefined4 *)(lVar1 + 8),0,this + 0x120,3,1,&local_90,
                 1,*(undefined4 *)(lVar1 + 0x18),&local_98,0,0,0);
      fVar8 = fVar8 + 0.01;
      if (param_1 < fVar8) goto LAB_00afca78;
    }
    lVar5 = lVar5 + 1;
    lVar4 = lVar4 + 0x1c;
  } while (lVar5 < 200);
  *(undefined4 *)(this + 0x158) = 2;
LAB_00afca78:
  if (lVar3 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

