
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::RenderForegroundParticles(CL_Vec2<float>, float) */

void __thiscall
Background_DigitalRain::RenderForegroundParticles
          (float param_1,Background_DigitalRain *this,float *param_3)

{
  float *pfVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  long lVar5;
  long lVar6;
  uint uVar7;
  long lVar8;
  long lVar9;
  ulong uVar10;
  ulong uVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  
  lVar5 = ___stack_chk_guard;
                    /* try { // try from 00c02d84 to 00d02d8b has its CatchHandler @ 00c03360 */
                    /* try { // try from 00c02d8c to 00d02d9f has its CatchHandler @ 00c03594 */
                    /* try { // try from 00c02da0 to 00d02daf has its CatchHandler @ 00c0359c */
  lVar6 = GetCamera();
                    /* try { // try from 00c02db0 to 00d02dbf has its CatchHandler @ 00c035a4 */
  fVar12 = 2.0 / *(float *)(lVar6 + 0x20);
  if (1.0 < fVar12) {
    fVar12 = 1.0;
  }
  uVar7 = (uint)(param_1 * 30.0 * fVar12);
  uVar2 = 1;
  if (uVar7 != 0) {
    uVar2 = uVar7;
  }
  GetCamera();
                    /* try { // try from 00c02de4 to 00d02deb has its CatchHandler @ 00c03360 */
  WorldCamera::GetViewableWorldRect();
  lVar6 = GetCamera();
                    /* try { // try from 00c02dec to 00d02dff has its CatchHandler @ 00c035ec */
  fVar17 = *(float *)(lVar6 + 0x34);
  lVar6 = GetBaseApp();
                    /* try { // try from 00c02e00 to 00d02e0f has its CatchHandler @ 00c035f4 */
  fVar12 = (float)RTFont::GetLineHeight((RTFont *)(lVar6 + 0x3f0),*(float *)(this + 0x2c));
                    /* try { // try from 00c02e14 to 00d02e1f has its CatchHandler @ 00c035fc */
  lVar8 = *(long *)(this + 0xa8);
  fVar12 = fVar12 * 0.7;
  uVar7 = 0;
  do {
                    /* try { // try from 00c02e44 to 00d02e4b has its CatchHandler @ 00c03360 */
    uVar11 = (ulong)uVar7;
                    /* try { // try from 00c02e4c to 00d02e5f has its CatchHandler @ 00c03644 */
    if ((ulong)((*(long *)(this + 0xb0) - lVar8 >> 4) * -0x5555555555555555) <= uVar11) break;
                    /* try { // try from 00c02e60 to 00d02e6f has its CatchHandler @ 00c0364c */
                    /* try { // try from 00c02e74 to 00d02e7f has its CatchHandler @ 00c03654 */
    if ((*(int *)(lVar8 + uVar11 * 0x30 + 0x10) != -1) &&
       (lVar9 = lVar8 + uVar11 * 0x30, *(long *)(lVar9 + 0x20) != *(long *)(lVar9 + 0x18))) {
      lVar9 = lVar8 + uVar11 * 0x30;
      fVar13 = param_3[1];
      fVar14 = *(float *)(this + 0x2c);
      uVar10 = 0;
                    /* try { // try from 00c02eac to 00d02edf has its CatchHandler @ 00c03360 */
      fVar15 = (*(float *)(lVar8 + uVar11 * 0x30 + 4) - fVar13) * fVar14 - fVar12 * 0.0;
      fVar16 = 1.0 - (fVar15 - fVar17) /
                     (fVar12 * (float)(int)((ulong)(*(long *)(lVar9 + 0x20) -
                                                   *(long *)(lVar9 + 0x18)) >> 3));
                    /* try { // try from 00c02ee0 to 00d03923 has its CatchHandler @ 00c02aa4 */
      iVar3 = 0xff;
      if (fVar17 < fVar15 && fVar16 <= 1.0) {
        iVar3 = (int)(fVar16 * 255.0);
      }
      if ((fVar17 < fVar15 && fVar16 <= 1.0) && fVar16 < 0.0) {
        iVar3 = 0;
      }
      while( true ) {
        pfVar1 = (float *)(lVar8 + uVar11 * 0x30);
        iVar4 = -0xf0f1000;
        if ((int)uVar10 != 0) {
          iVar4 = 0x3eda0000;
        }
        RTFont::DrawScaledSolidColor
                  ((RTFont *)(lVar6 + 0x3f0),(*pfVar1 - *param_3) * *(float *)(this + 0x28),
                   (pfVar1[1] - fVar13) * fVar14 - fVar12 * (float)uVar10,
                   (string *)(*(long *)(pfVar1 + 6) + uVar10 * 8),*(float *)(this + 0x28) * 0.7,
                   iVar3 + iVar4,(deque *)0x0,(RenderBatcher *)g_globalBatcher);
        lVar8 = *(long *)(this + 0xa8);
        uVar10 = (ulong)((int)uVar10 + 1);
        lVar9 = lVar8 + uVar11 * 0x30;
        if ((ulong)(*(long *)(lVar9 + 0x20) - *(long *)(lVar9 + 0x18) >> 3) <= uVar10) break;
        fVar13 = param_3[1];
        fVar14 = *(float *)(this + 0x2c);
      }
    }
    uVar7 = uVar7 + 1;
  } while (uVar7 < uVar2);
  if (___stack_chk_guard == lVar5) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

