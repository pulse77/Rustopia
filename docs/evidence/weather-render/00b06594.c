
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Snow::RenderForeground(CL_Vec2<float>, float) */

void __thiscall
Background_Snow::RenderForeground(float param_1,Background_Snow *this,float *param_3)

{
  float *pfVar1;
  long lVar2;
  long lVar3;
  undefined8 uVar4;
  int iVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  undefined4 local_90;
  undefined4 uStack_8c;
  float local_88;
  float local_84;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar2 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b0572c with catch @ 00b065b4 */
  local_78 = ___stack_chk_guard;
  lVar3 = GetWorldRenderer();
  uVar4 = ParticleSystem::GetImageSurface((ParticleSystem *)(lVar3 + 200));
  lVar3 = GetCamera();
                    /* catch() { ... } // from try @ 00b0576c with catch @ 00b065f4 */
  fVar6 = 2.0 / *(float *)(lVar3 + 0x20);
  if (1.0 < fVar6) {
    fVar6 = 1.0;
  }
  iVar5 = (int)(param_1 * 250.0 * fVar6);
  if (0 < iVar5) {
    lVar3 = 0;
    do {
                    /* catch() { ... } // from try @ 00b05820 with catch @ 00b0662c */
      pfVar1 = (float *)(*(long *)(this + 0x120) + lVar3);
      local_88 = *(float *)(this + 0x28) * 0.3;
      local_84 = *(float *)(this + 0x2c) * 0.3;
                    /* catch() { ... } // from try @ 00b05b4c with catch @ 00b06678 */
      local_90 = 0;
      uStack_8c = 0;
      SurfaceAnim::BlitRotatedAnim
                ((*pfVar1 - *param_3) * *(float *)(this + 0x28),
                 (pfVar1[1] - param_3[1]) * *(float *)(this + 0x2c),pfVar1[4],uVar4,0xf,3,&local_88,
                 1,0xffffffff,&local_90,0,0,0);
      lVar3 = lVar3 + 0x14;
      iVar5 = iVar5 + -1;
    } while (iVar5 != 0);
  }
  fVar8 = *(float *)(this + 0x20);
                    /* catch() { ... } // from try @ 00b05c68 with catch @ 00b066c4 */
  fVar9 = fVar8 * 0.0009765625;
  fVar6 = (float)(int)(*param_3 * -0.6 * *(float *)(this + 0x28) - fVar9 * *(float *)(this + 0x118))
  ;
  do {
    fVar7 = fVar6;
    fVar6 = fVar9 * 1024.0 + fVar7;
  } while (fVar6 < 0.0);
  if (fVar7 <= fVar8) {
                    /* catch() { ... } // from try @ 00b05944 with catch @ 00b066fc */
    do {
      local_80 = fVar9;
      fStack_7c = fVar9;
      Surface::BlitScaled(fVar7,-fVar9,0,this + 0xb0,&local_80,0,0xffffffff,0);
      fVar7 = fVar9 * 1024.0 + fVar7;
    } while (fVar7 <= fVar8);
  }
                    /* catch() { ... } // from try @ 00b05aa0 with catch @ 00b06734 */
  if (lVar2 == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

