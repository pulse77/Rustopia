/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldRenderer::DrawWater(std::vector<Tile*, std::allocator<Tile*> >&) */

void __thiscall WorldRenderer::DrawWater(WorldRenderer *this,vector *param_1)

{
  ushort uVar1;
  bool bVar2;
  SurfaceAnim *pSVar24;
  short sVar3;
  uint uVar4;
  uint uVar5;
  ulong uVar6;
  undefined8 uVar7;
  long lVar8;
  long lVar9;
  undefined4 *puVar10;
  undefined8 *puVar11;
  undefined8 *puVar12;
  long *plVar13;
  uint uVar14;
  int iVar15;
  long *plVar16;
  Tile *this_00;
  int iVar17;
  long lVar18;
  float fVar19;
  float fVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  undefined8 local_138;
  undefined4 local_130;
  undefined4 local_12c;
  undefined8 local_128;
  undefined4 local_120;
  undefined4 local_11c;
  float local_118;
  float fStack_114;
  undefined8 local_110;
  undefined8 local_108;
  float local_100;
  float fStack_fc;
  float local_f8;
  float fStack_f4;
  undefined8 local_f0;
  undefined8 local_e8;
  undefined4 local_e0;
  undefined4 local_dc;
  undefined8 local_d8;
  undefined4 local_d0;
  undefined4 local_cc;
  undefined8 local_c8;
  undefined4 local_c0;
  undefined4 local_bc;
  float local_b8;
  float fStack_b4;
  undefined8 local_b0;
  long local_a8;

  lVar8 = ___stack_chk_guard;
                    /* try { // try from 00a6ed2c to 00b6ed47 has its CatchHandler @ 00a7376c */
  uVar4 = 0;
  local_a8 = ___stack_chk_guard;
  bVar2 = false;
  plVar13 = *(long **)(param_1 + 8);
  uVar5 = uVar4;
  for (plVar16 = *(long **)param_1; plVar16 != plVar13; plVar16 = plVar16 + 1) {
                    /* try { // try from 00a6ed74 to 00b6ed7f has its CatchHandler @ 00a74a48 */
    uVar14 = (uint)*(ushort *)(*plVar16 + 8);
    uVar4 = uVar4 | (uVar14 & 0x400) >> 10;
    uVar5 = uVar5 | (uVar14 & 0x1000) >> 0xc;
    uVar6 = IsDarkened((uint)*(ushort *)(*plVar16 + 6));
    if (((uVar6 & 1) != 0) && (0.0 < *(float *)(*plVar16 + 0x44))) {
      bVar2 = true;
    }
    plVar13 = *(long **)(param_1 + 8);
  }
                    /* try { // try from 00a6edac to 00b6eddb has its CatchHandler @ 00a74974 */
  if ((bVar2) || (uVar5 != 0 || uVar4 != 0)) {
    RenderBatcher::Flush((RenderBatcher *)g_globalBatcher,0);
    glDepthMask(1);
    glClear(0x100);
    glEnable(0xb71);
    glDepthFunc(0x201);
                    /* try { // try from 00a6edec to 00b6edff has its CatchHandler @ 00a73800 */
    if (uVar5 != 0 || uVar4 != 0) {
      puVar12 = *(undefined8 **)param_1;
      if (puVar12 != *(undefined8 **)(param_1 + 8)) {
        do {
          this_00 = (Tile *)*puVar12;
          uVar4 = *(uint *)(this_00 + 8);
          if ((uVar4 >> 10 & 1) != 0) {
                    /* try { // try from 00a6ee38 to 00b6ee53 has its CatchHandler @ 00a73808 */
            uVar7 = GetCamera();
            local_b8 = (float)(uVar4 >> 0x10 & 0xff) * 32.0;
            fStack_b4 = (float)(uVar4 >> 0x18) * 32.0;
            WorldCamera::WorldToScreen(&local_b0,uVar7,&local_b8);
            pSVar24._4_4_ = local_b0._4_4_;
            pSVar24._0_4_ = (SurfaceAnim *)local_b0;
            uVar4 = WorldTileMap::ChooseVisual_Flag
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               *(ushort *)(this_00 + 10) & 0xff,
                               (uint)(*(ushort *)(this_00 + 10) >> 8),0x400);
                    /* try { // try from 00a6ee80 to 00b6ee8b has its CatchHandler @ 00a74a4c */
            sVar3 = Tile::GetItemID(this_00);
            if ((sVar3 == 0x15e2) && (((byte)this_00[8] >> 6 & 1) != 0)) {
              uVar7 = *(undefined8 *)(this + 0x40);
              uVar5 = uVar4 + 7;
              if (-1 < (int)uVar4) {
                uVar5 = uVar4;
              }
              iVar17 = (int)uVar4 % 8;
              iVar15 = (int)uVar5 >> 3;
              lVar8 = GetCamera();
              local_c0 = *(undefined4 *)(lVar8 + 0x20);
              puVar10 = &local_c0;
                    /* try { // try from 00a6ef44 to 00b6ef5f has its CatchHandler @ 00a738a4 */
              local_bc = *(undefined4 *)(lVar8 + 0x24);
              local_c8 = 0;
              puVar11 = &local_c8;
            }
            else {
              sVar3 = Tile::GetItemID(this_00);
                    /* try { // try from 00a6eeb8 to 00b6eee7 has its CatchHandler @ 00a74978 */
              if ((sVar3 == 0x1232) && (((byte)this_00[8] >> 6 & 1) != 0)) {
                uVar7 = *(undefined8 *)(this + 0x48);
                uVar5 = uVar4 + 7;
                if (-1 < (int)uVar4) {
                  uVar5 = uVar4;
                }
                iVar17 = (int)uVar4 % 8;
                iVar15 = (int)uVar5 >> 3;
                lVar8 = GetCamera();
                    /* try { // try from 00a6ef8c to 00b6ef97 has its CatchHandler @ 00a74a50 */
                local_d0 = *(undefined4 *)(lVar8 + 0x20);
                puVar10 = &local_d0;
                local_cc = *(undefined4 *)(lVar8 + 0x24);
                local_d8 = 0;
                puVar11 = &local_d8;
              }
              else {
                uVar7 = *(undefined8 *)(this + 0x30);
                uVar5 = uVar4 + 7;
                if (-1 < (int)uVar4) {
                  uVar5 = uVar4;
                }
                iVar17 = uVar4 - (uVar5 & 0xfffffff8);
                iVar15 = (int)uVar5 >> 3;
                lVar8 = GetCamera();
                local_e0 = *(undefined4 *)(lVar8 + 0x20);
                puVar10 = &local_e0;
                    /* try { // try from 00a6eef8 to 00b6ef0b has its CatchHandler @ 00a7389c */
                local_dc = *(undefined4 *)(lVar8 + 0x24);
                local_e8 = 0;
                puVar11 = &local_e8;
                    /* try { // try from 00a6ef0c to 00b6ef43 has its CatchHandler @ 00a72184 */
              }
            }
                    /* try { // try from 00a6efc4 to 00b6eff3 has its CatchHandler @ 00a7497c */
            SurfaceAnim::BlitScaledAnim
                      (pSVar24._0_4_,pSVar24._4_4_,0,uVar7,iVar17,iVar15,puVar10,0,0xffffffaa,
                       puVar11,0,0,g_globalBatcher,0);
          }
          uVar4 = *(uint *)(this_00 + 8);
          if ((uVar4 >> 0xc & 1) != 0) {
            fVar19 = (float)SinPulseByMS(700);
            uVar1 = *(ushort *)(this_00 + 0xc);
                    /* try { // try from 00a6f004 to 00b6f017 has its CatchHandler @ 00a73938 */
            iVar15 = (int)((ulong)uVar1 * 0xbacf914d >> 0x20);
                    /* try { // try from 00a6f018 to 00b6f04f has its CatchHandler @ 00a721c4 */
            fVar20 = (float)SinPulseByMS(((uint)uVar1 +
                                         (iVar15 + ((uint)uVar1 - iVar15 >> 1) >> 5) * -0x25) * 0x17
                                         + 400);
            fVar21 = (float)NEON_ucvtf((uint)(byte)this_00[0xb]);
                    /* try { // try from 00a6f050 to 00b6f06b has its CatchHandler @ 00a73940 */
            fVar22 = (float)SinPulseByMS(0x32a);
            fVar23 = (float)SinPulseByMS((0x29 - ((uint)*(ushort *)(this_00 + 0xc) +
                                                 (*(ushort *)(this_00 + 0xc) / 0x29) * -0x29)) *
                                         0x19 + 0x14a);
                    /* try { // try from 00a6f098 to 00b6f0a3 has its CatchHandler @ 00a74a54 */
            uVar7 = GetCamera();
            local_f8 = (float)(uVar4 >> 0x10 & 0xff) * 32.0 + fVar19 + fVar19 + fVar20 + 16.0;
            fStack_f4 = fVar23 + fVar21 * 32.0 + fVar22 * 3.0 + -5.0 + 16.0;
            WorldCamera::WorldToScreen(&local_f0,uVar7,&local_f8);
            pSVar24._4_4_ = local_f0._4_4_;
            pSVar24._0_4_ = (SurfaceAnim *)local_f0;
            uVar5 = WorldTileMap::ChooseVisual_Flag
                              ((WorldTileMap *)(*(long *)(this + 8) + 0x10),
                               *(ushort *)(this_00 + 10) & 0xff,
                               (uint)(*(ushort *)(this_00 + 10) >> 8),0x1000);
                    /* try { // try from 00a6f0d0 to 00b6f0ff has its CatchHandler @ 00a74980 */
            lVar8 = GetCamera();
            uVar4 = uVar5 + 7;
            if (-1 < (int)uVar5) {
              uVar4 = uVar5;
            }
            local_100 = *(float *)(lVar8 + 0x20) * 1.1;
            fStack_fc = *(float *)(lVar8 + 0x24) * 1.1;
            local_108 = 0;
                    /* try { // try from 00a6f110 to 00b6f123 has its CatchHandler @ 00a739d4 */
                    /* try { // try from 00a6f124 to 00b6f15b has its CatchHandler @ 00a72204 */
            SurfaceAnim::BlitScaledAnim
                      (pSVar24._0_4_,pSVar24._4_4_,0,*(undefined8 *)(this + 0x38),
                       uVar5 - (uVar4 & 0xfffffff8),(int)uVar4 >> 3,&local_100,1,0xffffffb4,
                       &local_108,0,0,g_globalBatcher,0);
          }
          puVar12 = puVar12 + 1;
        } while (puVar12 != *(undefined8 **)(param_1 + 8));
      }
                    /* try { // try from 00a6f15c to 00b6f177 has its CatchHandler @ 00a739dc */
      RenderBatcher::Flush((RenderBatcher *)g_globalBatcher,0);
      glClear(0x100);
      lVar8 = ___stack_chk_guard;
    }
    if (bVar2) {
      plVar16 = *(long **)param_1;
      if (plVar16 != *(long **)(param_1 + 8)) {
        do {
          lVar18 = *plVar16;
                    /* try { // try from 00a6f1a4 to 00b6f1af has its CatchHandler @ 00a74a58 */
          uVar6 = IsDarkened((uint)*(ushort *)(lVar18 + 6));
          if ((uVar6 & 1) != 0) {
            if (0.0 < *(float *)(lVar18 + 0x40)) {
              uVar1 = *(ushort *)(lVar18 + 10);
              uVar7 = GetCamera();
                    /* try { // try from 00a6f1dc to 00b6f20b has its CatchHandler @ 00a74984 */
              local_118 = (float)(uVar1 & 0xff) * 32.0;
              fStack_114 = (float)(uVar1 >> 8) * 32.0;
              WorldCamera::WorldToScreen(&local_110,uVar7,&local_118);
              pSVar24._4_4_ = local_110._4_4_;
              pSVar24._0_4_ = (SurfaceAnim *)local_110;
              iVar15 = 0xff;
              if (*(char *)(lVar18 + 0x48) == '\0') {
                iVar15 = (int)(*(float *)(lVar18 + 0x40) * 255.0);
              }
              if (10 < iVar15) {
                lVar9 = GetGameLogic();
                uVar6 = PlayerItems::NightVisionOn((PlayerItems *)(lVar9 + 400));
                uVar7 = *(undefined8 *)(this + 0x30);
                    /* try { // try from 00a6f21c to 00b6f22f has its CatchHandler @ 00a73a70 */
                lVar9 = GetCamera();
                if ((uVar6 & 1) == 0) {
                  local_12c = *(undefined4 *)(lVar9 + 0x24);
                  local_138 = 0;
                  puVar10 = &local_130;
                  puVar12 = &local_138;
                    /* try { // try from 00a6f2b0 to 00b6f2bb has its CatchHandler @ 00a74a5c */
                  local_130 = *(undefined4 *)(lVar9 + 0x20);
                }
                else {
                    /* try { // try from 00a6f230 to 00b6f267 has its CatchHandler @ 00a7223c */
                  local_11c = *(undefined4 *)(lVar9 + 0x24);
                  local_128 = 0;
                  iVar15 = iVar15 + 0x800000;
                  puVar10 = &local_120;
                  puVar12 = &local_128;
                  local_120 = *(undefined4 *)(lVar9 + 0x20);
                    /* try { // try from 00a6f268 to 00b6f283 has its CatchHandler @ 00a73a78 */
                }
                SurfaceAnim::BlitScaledAnim
                          (pSVar24._0_4_,pSVar24._4_4_,0,uVar7,0,0,puVar10,0,iVar15,puVar12,0,0,
                           g_globalBatcher,0);
              }
            }
            *(undefined4 *)(lVar18 + 0x40) = *(undefined4 *)(lVar18 + 0x44);
          }
          plVar16 = plVar16 + 1;
        } while (plVar16 != *(long **)(param_1 + 8));
      }
                    /* try { // try from 00a6f2e8 to 00b6f317 has its CatchHandler @ 00a74988 */
      RenderBatcher::Flush((RenderBatcher *)g_globalBatcher,0);
    }
    glDisable(0xb71);
    glDepthFunc(0x203);
    glDepthMask(0);
  }
  if (lVar8 == local_a8) {
                    /* try { // try from 00a6f328 to 00b6f33b has its CatchHandler @ 00a73b0c */
                    /* try { // try from 00a6f33c to 00b6f373 has its CatchHandler @ 00a72274 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
