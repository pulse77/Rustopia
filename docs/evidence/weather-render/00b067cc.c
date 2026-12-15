/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Snow::Update() */

void __thiscall Background_Snow::Update(Background_Snow *this)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  uint uVar5;
  long lVar6;
  int iVar7;
  long lVar8;
  undefined4 uVar9;
  float fVar10;
  float fVar11;
  undefined1 local_b0 [16];
  float local_a0;
  float fStack_9c;
  float fStack_98;
  float fStack_94;
  long local_88;

  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b05890 with catch @ 00b067d0 */
                    /* catch() { ... } // from try @ 00b058a4 with catch @ 00b067d8 */
  local_88 = ___stack_chk_guard;
  lVar6 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b058f8 with catch @ 00b06820 */
                    /* catch() { ... } // from try @ 00b0590c with catch @ 00b06828 */
  fVar11 = (float)*(int *)(lVar6 + 0x308) / 1000.0;
  fVar10 = *(float *)(this + 0x118) + fVar11 * 200.0 * 0.1;
  if (1024.0 <= fVar10) {
    fVar10 = fVar10 + -1024.0;
  }
  *(float *)(this + 0x118) = fVar10;
                    /* catch() { ... } // from try @ 00b0592c with catch @ 00b06860 */
  GetCamera();
                    /* catch() { ... } // from try @ 00b059c4 with catch @ 00b06868 */
  WorldCamera::GetViewableWorldRect();
                    /* catch() { ... } // from try @ 00b059d8 with catch @ 00b06870 */
                    /* catch() { ... } // from try @ 00b059ec with catch @ 00b06878 */
                    /* catch() { ... } // from try @ 00b05a04 with catch @ 00b06880 */
  if ((0.0 < *(float *)(this + 0x9c)) &&
     (fVar10 = *(float *)(this + 0x9c) - fVar11, *(float *)(this + 0x9c) = fVar10, fVar10 <= 0.0)) {
                    /* catch() { ... } // from try @ 00b05a10 with catch @ 00b06888 */
                    /* catch() { ... } // from try @ 00b05a24 with catch @ 00b06890 */
    lVar6 = -5000;
    *(undefined4 *)(this + 0x9c) = 0;
    do {
      fVar4 = fStack_94;
      fVar3 = fStack_98;
      fVar2 = fStack_9c;
      fVar10 = local_a0;
      lVar8 = *(long *)(this + 0x120);
      RandomRange(0,4);
      uVar9 = RandomRangeFloat(0.0,360.0);
      lVar8 = lVar8 + lVar6;
      *(undefined4 *)(lVar8 + 0x1398) = uVar9;
      Random(2);
                    /* catch() { ... } // from try @ 00b05a60 with catch @ 00b068e8 */
      uVar9 = RandomRangeFloat(fVar10,fVar3);
      *(undefined4 *)(lVar8 + 5000) = uVar9;
                    /* catch() { ... } // from try @ 00b05a74 with catch @ 00b068f0 */
                    /* catch() { ... } // from try @ 00b05a88 with catch @ 00b068f8 */
      uVar9 = RandomRangeFloat(fVar2,fVar4);
      *(undefined4 *)(lVar8 + 0x138c) = uVar9;
      uVar9 = RandomRangeFloat(-30.0,30.0);
      *(undefined4 *)(lVar8 + 0x1390) = uVar9;
      uVar9 = RandomRangeFloat(30.0,50.0);
      lVar6 = lVar6 + 0x14;
      *(undefined4 *)(lVar8 + 0x1394) = uVar9;
    } while (lVar6 != 0);
    *(undefined4 *)(this + 0xa4) = *(undefined4 *)(this + 0x28);
    *(undefined4 *)(this + 0xa8) = *(undefined4 *)(this + 0x2c);
                    /* catch() { ... } // from try @ 00b05b34 with catch @ 00b06930 */
  }
  lVar6 = 0;
                    /* catch() { ... } // from try @ 00b05b88 with catch @ 00b06938 */
  iVar7 = 0;
  lVar8 = 0xfa;
                    /* catch() { ... } // from try @ 00b05bb0 with catch @ 00b06940 */
  do {
    uVar5 = Snowflake::Update((Snowflake *)0x0,*(long *)(this + 0x120) + lVar6,local_b0);
    lVar6 = lVar6 + 0x14;
    iVar7 = (uVar5 & 1) + iVar7;
    lVar8 = lVar8 + -1;
  } while (lVar8 != 0);
                    /* catch() { ... } // from try @ 00b05c24 with catch @ 00b06978 */
  if (0x3e < iVar7) {
    *(float *)(this + 0x9c) = fVar11;
  }
                    /* catch() { ... } // from try @ 00b05c40 with catch @ 00b06980 */
  if (lVar1 == local_88) {
                    /* catch() { ... } // from try @ 00b05c50 with catch @ 00b06994 */
                    /* catch() { ... } // from try @ 00b05c8c with catch @ 00b0699c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
