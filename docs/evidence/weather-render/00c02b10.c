/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::Render(CL_Vec2<float>, float) */

void __thiscall
Background_DigitalRain::Render
          (Background_DigitalRain *param_1,Background_DigitalRain *this,float *param_3)

{
  float *pfVar1;
  uint uVar2;
  uint uVar3;
  long lVar4;
  uint uVar5;
  long lVar6;
  long lVar7;
  ulong uVar8;
  ulong uVar9;
  float fVar10;
  float local_98;
  float local_94;
  float local_90;
  float fStack_8c;
  long local_88;

  lVar4 = ___stack_chk_guard;
                    /* try { // try from 00c02b18 to 00d02b1f has its CatchHandler @ 00c033bc */
                    /* try { // try from 00c02b24 to 00d02b2b has its CatchHandler @ 00c033c4 */
                    /* try { // try from 00c02b40 to 00d02b47 has its CatchHandler @ 00c03360 */
                    /* try { // try from 00c02b48 to 00d02b5b has its CatchHandler @ 00c033cc */
  local_88 = ___stack_chk_guard;
                    /* try { // try from 00c02b5c to 00d02b6b has its CatchHandler @ 00c033d4 */
                    /* try { // try from 00c02b6c to 00d02b7b has its CatchHandler @ 00c033dc */
  fStack_8c = *(float *)(this + 0x24) * 0.001953125;
  local_90 = *(float *)(this + 0x20) * 0.001953125 + *(float *)(this + 0x20) * 0.001953125;
  Surface::BlitScaled(0,0xc1200000,0,this + 0xd8,&local_90,0,0xffffffff,0);
  if (0.1 < SUB84(param_1,0)) {
    lVar4 = GetWorldRenderer();
                    /* try { // try from 00c02bac to 00d02bb3 has its CatchHandler @ 00c03360 */
    ParticleSystem::GetImageSurface((ParticleSystem *)(lVar4 + 200));
    lVar4 = GetCamera();
                    /* try { // try from 00c02bb4 to 00d02bc7 has its CatchHandler @ 00c03434 */
                    /* try { // try from 00c02bc8 to 00d02bd7 has its CatchHandler @ 00c0343c */
    fVar10 = 2.0 / *(float *)(lVar4 + 0x20);
    if (1.0 < fVar10) {
      fVar10 = 1.0;
    }
                    /* try { // try from 00c02bd8 to 00d02be7 has its CatchHandler @ 00c03444 */
    uVar5 = (uint)(SUB84(param_1,0) * 200.0 * fVar10);
    uVar2 = 1;
    if (uVar5 != 0) {
      uVar2 = uVar5;
    }
    lVar4 = GetBaseApp();
    fVar10 = (float)RTFont::GetLineHeight((RTFont *)(lVar4 + 0x3f0),*(float *)(this + 0x2c));
    lVar6 = *(long *)(this + 0xc0);
                    /* try { // try from 00c02c10 to 00d02c17 has its CatchHandler @ 00c03360 */
                    /* try { // try from 00c02c18 to 00d02c2b has its CatchHandler @ 00c0348c */
    uVar5 = 0;
                    /* try { // try from 00c02c2c to 00d02c3b has its CatchHandler @ 00c03494 */
    do {
      uVar8 = (ulong)uVar5;
                    /* try { // try from 00c02c3c to 00d02c4b has its CatchHandler @ 00c0349c */
      if ((ulong)((*(long *)(this + 200) - lVar6 >> 4) * -0x5555555555555555) <= uVar8) break;
      if ((*(int *)(lVar6 + uVar8 * 0x30 + 0x10) != -1) &&
         (lVar7 = lVar6 + uVar8 * 0x30, *(long *)(lVar7 + 0x20) != *(long *)(lVar7 + 0x18))) {
                    /* try { // try from 00c02c74 to 00d02c7b has its CatchHandler @ 00c03360 */
        uVar9 = 0;
        do {
                    /* try { // try from 00c02c7c to 00d02c8f has its CatchHandler @ 00c034e4 */
          pfVar1 = (float *)(lVar6 + uVar8 * 0x30);
                    /* try { // try from 00c02c90 to 00d02c9f has its CatchHandler @ 00c034ec */
                    /* try { // try from 00c02ca0 to 00d02caf has its CatchHandler @ 00c034f4 */
          uVar3 = 0x51bc5bff;
          if ((int)uVar9 != 0) {
            uVar3 = 0xa5f06ff;
          }
          RTFont::DrawScaledSolidColor
                    ((RTFont *)(lVar4 + 0x3f0),(*pfVar1 - *param_3) * *(float *)(this + 0x28),
                     (pfVar1[1] - param_3[1]) * *(float *)(this + 0x2c) -
                     fVar10 * 0.4 * (float)uVar9,(string *)(*(long *)(pfVar1 + 6) + uVar9 * 8),
                     *(float *)(this + 0x28) * 0.4,uVar3,(deque *)0x0,
                     (RenderBatcher *)g_globalBatcher);
          lVar6 = *(long *)(this + 0xc0);
          uVar9 = (ulong)((int)uVar9 + 1);
          lVar7 = lVar6 + uVar8 * 0x30;
                    /* try { // try from 00c02cd8 to 00d02cdf has its CatchHandler @ 00c03360 */
                    /* try { // try from 00c02ce0 to 00d02cf3 has its CatchHandler @ 00c0353c */
        } while (uVar9 < (ulong)(*(long *)(lVar7 + 0x20) - *(long *)(lVar7 + 0x18) >> 3));
      }
      uVar5 = uVar5 + 1;
                    /* try { // try from 00c02cf4 to 00d02d03 has its CatchHandler @ 00c03544 */
    } while (uVar5 < uVar2);
    local_98 = *param_3;
                    /* try { // try from 00c02d04 to 00d02d13 has its CatchHandler @ 00c0354c */
    local_94 = param_3[1];
    RenderForegroundParticles(param_1,this,&local_98);
    lVar4 = ___stack_chk_guard;
  }
  if (lVar4 == local_88) {
                    /* try { // try from 00c02d34 to 00d02d3f has its CatchHandler @ 00c03360 */
                    /* try { // try from 00c02d4c to 00d02d6f has its CatchHandler @ 00c03368 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
