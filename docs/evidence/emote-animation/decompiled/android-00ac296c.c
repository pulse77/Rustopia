/* WARNING: Removing unreachable block (ram,0x00ac3270) */
/* WARNING: Removing unreachable block (ram,0x00ac3290) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderData::UpdateDance() */
void __thiscall AvatarRenderData::UpdateDance(AvatarRenderData *this)
{
  AvatarRenderData *pAVar1;
  uint uVar2;
  AvatarRenderData AVar3;
  ushort uVar4;
  char cVar5;
  undefined4 uVar6;
  long lVar7;
  bool bVar8;
  bool bVar9;
  bool bVar10;
  int iVar11;
  uint uVar12;
  BaseApp *pBVar13;
  WorldRenderer *pWVar14;
  long lVar15;
  GameLogicComponent *pGVar16;
  undefined8 *puVar17;
  ItemInfoManager *pIVar18;
  int *piVar19;
  undefined *puVar20;
  float fVar21;
  float fVar22;
  undefined8 uVar23;
  undefined8 uVar24;
  float fVar25;
  undefined4 uVar26;
  ParticleSystem *pPVar28;
  float fVar27;
  long local_d0;
  undefined4 local_c8;
  undefined4 local_c4;
  undefined1 auStack_c0 [8];
  long local_b8;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined1 auStack_a8 [8];
  long local_a0;
  undefined4 local_98;
  undefined4 local_94;
  long local_90;
  undefined4 local_88;
  undefined4 local_84;
  long local_78;
  lVar7 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  if ((10.0 < ABS(*(float *)(this + 0x1258))) || (10.0 < ABS(*(float *)(this + 0x125c)))) {
                    /* try { // try from 00ac29d4 to 00bc29e7 has its CatchHandler @ 00ac3034 */
    this[0x12b4] = (AvatarRenderData)0x1;
    AVar3 = this[0x12c8];
                    /* try { // try from 00ac29ec to 00bc2a13 has its CatchHandler @ 00ac2e64 */
    uVar6 = 0xc0000000;
    uVar26 = 0;
    if (AVar3 != (AvatarRenderData)0x0) {
      uVar26 = 0xc0000000;
      uVar6 = 0;
    }
    this[0x12f1] = (AvatarRenderData)(AVar3 == (AvatarRenderData)0x0);
    *(undefined4 *)(this + 0x12d8) = uVar26;
    *(undefined4 *)(this + 0x12e0) = uVar6;
    *(undefined4 *)(this + 0x12d4) = uVar26;
    *(undefined4 *)(this + 0x12dc) = uVar6;
    this[0x12c8] = (AvatarRenderData)('\x01' - (char)AVar3);
  }
  else {
    uVar4 = *(ushort *)(this + 0x1a);
                    /* try { // try from 00ac2a50 to 00bc2a5b has its CatchHandler @ 00ac3184 */
    if (uVar4 < 0x1224) {
      if (uVar4 < 0x6b0) {
        if ((uVar4 == 0x622) || (uVar4 == 0x6ae)) {
LAB_00ac2ab4:
          UpdateDanceGuitar(this);
          goto LAB_00ac2bd8;
        }
      }
      else {
        if (uVar4 == 0x6b0) goto LAB_00ac2ab4;
        if (uVar4 == 0x6b2) {
          UpdateDanceTambourine(this);
          goto LAB_00ac2bd8;
        }
      }
    }
    else if (uVar4 < 0x1c4e) {
      if (uVar4 == 0x1224) {
        UpdateDanceSaxamaphone(this);
LAB_00ac2bd8:
        uVar2 = *(uint *)(this + 0x16d4);
        if (uVar2 != 0) {
          pBVar13 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar13);
          uVar12 = GetTick();
          if (uVar2 < uVar12) {
            this[0x12b4] = (AvatarRenderData)0x0;
            *(undefined4 *)(this + 0x16d4) = 0;
          }
        }
        goto LAB_00ac2a14;
      }
                    /* try { // try from 00ac2a88 to 00bc2ab7 has its CatchHandler @ 00ac30d8 */
      if (uVar4 == 0x179c) goto LAB_00ac2ab4;
    }
    else {
                    /* try { // try from 00ac2ac8 to 00bc2ad3 has its CatchHandler @ 00ac2e5c */
      if (uVar4 == 0x1c4e) {
        UpdateDanceLyre(this);
        goto LAB_00ac2bd8;
      }
      if (uVar4 == 0x1f3c) {
        UpdateDanceLyre(this);
        uVar2 = *(uint *)(this + 0x16d4);
        if (uVar2 != 0) {
          pBVar13 = (BaseApp *)GetBaseApp();
          BaseApp::GetActiveTimingSystem(pBVar13);
                    /* try { // try from 00ac2af0 to 00bc2b03 has its CatchHandler @ 00ac30d0 */
          uVar12 = GetTick();
          if (uVar2 < uVar12) {
            this[0x12b4] = (AvatarRenderData)0x0;
                    /* try { // try from 00ac2b04 to 00bc2b17 has its CatchHandler @ 00ac2e9c */
            *(undefined4 *)(this + 0x16d4) = 0;
          }
        }
        if (this[0x127e] == (AvatarRenderData)0x0) {
          pWVar14 = (WorldRenderer *)GetWorldRenderer();
          WorldRenderer::AddHumanMusicSource
                    (pWVar14,*(float *)(this + 0x1250),*(float *)(this + 0x1254),0x1f3c);
        }
        fVar22 = *(float *)(this + 0x1250);
                    /* try { // try from 00ac2b34 to 00bc2b47 has its CatchHandler @ 00ac30d4 */
        *(undefined4 *)(this + 0x1378) = 0x15;
        fVar21 = (float)RandomRangeFloat(-4.0,4.0);
                    /* try { // try from 00ac2b48 to 00bc2b5b has its CatchHandler @ 00ac2ed4 */
        fVar27 = *(float *)(this + 0x1254);
        fVar25 = (float)RandomRangeFloat(-4.0,4.0);
                    /* try { // try from 00ac2b5c to 00bc305b has its CatchHandler @ 00ac2764 */
        iVar11 = Random(6);
        if (iVar11 == 0) {
          iVar11 = Random(3);
          lVar15 = GetWorldRenderer();
          if (iVar11 == 0) {
            if (lVar7 == local_78) {
              uVar23 = 0x16;
              goto LAB_00ac2cc8;
            }
          }
          else if (lVar7 == local_78) {
            uVar23 = 0x17;
LAB_00ac2cc8:
            ParticleSystem::Add((ParticleSystem *)(fVar22 + -20.0 + fVar21),
                                (float)(int)fVar27 + -40.0 + fVar25,0,0x3f800000,0,lVar15 + 200,
                                uVar23,0);
            return;
          }
          goto LAB_00ac32b0;
        }
        goto LAB_00ac2a14;
      }
    }
    *(float *)(this + 0x12bc) = *(float *)(this + 0x1334) + *(float *)(this + 0x12bc);
    this[0x12f0] = (AvatarRenderData)0x8;
    if (uVar4 == 0xce4) {
      if (this[0x127e] == (AvatarRenderData)0x0) {
        pWVar14 = (WorldRenderer *)GetWorldRenderer();
        fVar21 = *(float *)(this + 0x1250);
        fVar25 = *(float *)(this + 0x1254);
        iVar11 = 0xce4;
        goto LAB_00ac2d20;
      }
LAB_00ac2d24:
      this[0x12f0] = (AvatarRenderData)0x11;
    }
    else {
      if (*(short *)(this + 0x1c) != 0xdb8) {
        if (*(short *)(this + 0x16) == 0x1a7c) {
          if (this[0x127e] == (AvatarRenderData)0x0) {
            pWVar14 = (WorldRenderer *)GetWorldRenderer();
            fVar21 = *(float *)(this + 0x1250);
            fVar25 = *(float *)(this + 0x1254);
            iVar11 = 0x1a7c;
LAB_00ac2d20:
            WorldRenderer::AddHumanMusicSource(pWVar14,fVar21,fVar25,iVar11);
          }
        }
        else {
          if (*(short *)(this + 0x1c) != 0x1df6) goto LAB_00ac2d2c;
          if (this[0x127e] == (AvatarRenderData)0x0) {
            pWVar14 = (WorldRenderer *)GetWorldRenderer();
            fVar21 = *(float *)(this + 0x1250);
            fVar25 = *(float *)(this + 0x1254);
            iVar11 = 0x1df6;
            goto LAB_00ac2d20;
          }
        }
        goto LAB_00ac2d24;
      }
      if (this[0x127e] == (AvatarRenderData)0x0) {
        pWVar14 = (WorldRenderer *)GetWorldRenderer();
        WorldRenderer::AddHumanMusicSource
                  (pWVar14,*(float *)(this + 0x1250),*(float *)(this + 0x1254),0xdb8);
      }
    }
LAB_00ac2d2c:
    pAVar1 = this + 0x12f1;
    AVar3 = *pAVar1;
    if ((byte)AVar3 < 2) {
      if ((this[0x12b4] != (AvatarRenderData)0x9) && (this[0x132d] == (AvatarRenderData)0x0)) {
        this[0x1285] = (AvatarRenderData)0x0;
        *(float *)(this + 0x1324) =
             *(float *)(this + 0x1270) + *(float *)(this + 0x1250) + -7.0 + 0.0;
        *(float *)(this + 0x1328) = *(float *)(this + 0x1254) + -12.0 + *(float *)(this + 0x1274);
        if (*(long *)(this + 0x15d8) != 0) {
          *(undefined1 *)(*(long *)(this + 0x15d8) + 0xd9) = 0;
        }
      }
    }
    else if ((this[0x12b4] != (AvatarRenderData)0x9) && (this[0x132d] == (AvatarRenderData)0x0)) {
      this[0x1285] = (AvatarRenderData)0x1;
      *(float *)(this + 0x1324) =
           *(float *)(this + 0x1270) + *(float *)(this + 0x1250) + -7.0 + 14.0;
      *(float *)(this + 0x1328) = *(float *)(this + 0x1254) + -12.0 + *(float *)(this + 0x1274);
      if (*(long *)(this + 0x15d8) != 0) {
        *(undefined1 *)(*(long *)(this + 0x15d8) + 0xd9) = 1;
      }
    }
    if (((byte)AVar3 | 2) == 2) {
      puVar20 = &DAT_01126438;
      bVar10 = this[0x12f2] == (AvatarRenderData)0x0;
    }
    else {
      puVar20 = &DAT_01126440;
      bVar10 = this[0x12f2] == (AvatarRenderData)0x1;
    }
    fVar25 = *(float *)(puVar20 + (ulong)bVar10 * 4);
                    /* catch() { ... } // from try @ 00ac27f8 with catch @ 00ac2e5c
                       catch() { ... } // from try @ 00ac2864 with catch @ 00ac2e5c
                       catch() { ... } // from try @ 00ac28c0 with catch @ 00ac2e5c
                       catch() { ... } // from try @ 00ac292c with catch @ 00ac2e5c
                       catch() { ... } // from try @ 00ac2ac8 with catch @ 00ac2e5c */
                    /* catch() { ... } // from try @ 00ac29ec with catch @ 00ac2e64 */
    fVar21 = ABS(fVar25 - *(float *)(this + 0x12e4));
    bVar10 = false;
    bVar8 = true;
    bVar9 = false;
    if (fVar21 < 180.0) {
      bVar10 = false;
      bVar8 = false;
      bVar9 = true;
      if (!NAN(fVar21)) {
        bVar10 = fVar21 < 90.0;
        bVar8 = fVar21 == 90.0;
        bVar9 = false;
      }
    }
    fVar22 = *(float *)(this + 0x1334);
                    /* catch() { ... } // from try @ 00ac2b04 with catch @ 00ac2e9c */
    fVar21 = 1000.0;
    if (bVar8 || bVar10 != bVar9) {
      fVar21 = 560.0;
    }
    TurnAngleToward_Degrees((float *)(this + 0x12e4),fVar25,fVar22 * fVar21);
    TurnAngleToward_Degrees((float *)(this + 0x12e8),360.0 - fVar25,fVar22 * fVar21);
                    /* catch() { ... } // from try @ 00ac2b48 with catch @ 00ac2ed4 */
    SetFloatWithTarget((float *)(this + 0x12d4),*(float *)(this + 0x12d8),
                       *(float *)(this + 0x1334) * 10.0);
    SetFloatWithTarget((float *)(this + 0x12dc),*(float *)(this + 0x12e0),
                       *(float *)(this + 0x1334) * 10.0);
                    /* catch() { ... } // from try @ 00ac27d8 with catch @ 00ac2f0c */
                    /* catch() { ... } // from try @ 00ac2820 with catch @ 00ac2f14 */
    if ((fVar25 + -1.0 <= *(float *)(this + 0x12e4)) && (*(float *)(this + 0x12e4) <= fVar25 + 1.0))
    {
                    /* catch() { ... } // from try @ 00ac2830 with catch @ 00ac2f1c */
      this[0x12f2] = (AvatarRenderData)('\x01' - (char)this[0x12f2]);
      if (*(short *)(this + 0x1a) == 0xce4) {
        lVar15 = GetWorldRenderer();
        lVar15 = lVar15 + 200;
        pPVar28._0_4_ = (ParticleSystem *)(*(float *)(this + 0x1250) + 12.0);
        fVar21 = *(float *)(this + 0x1254) + -6.0;
      }
      else if (*(short *)(this + 0x16) == 0x1a7c) {
        lVar15 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
                    /* catch() { ... } // from try @ 00ac2870 with catch @ 00ac2f74 */
        pPVar28._0_4_ = *(ParticleSystem **)(this + 0x1250);
        fVar21 = *(float *)(this + 0x1254);
        lVar15 = lVar15 + 200;
      }
      else {
        if (*(short *)(this + 0x1c) != 0x1df6) goto LAB_00ac300c;
        lVar15 = GetWorldRenderer();
        fVar21 = *(float *)(this + 0x1254);
                    /* WARNING: Load size is inaccurate */
        pPVar28._0_4_ = *(ParticleSystem **)(this + 0x1250);
        lVar15 = lVar15 + 200;
                    /* catch() { ... } // from try @ 00ac287c with catch @ 00ac2fac */
                    /* catch() { ... } // from try @ 00ac288c with catch @ 00ac2fb4 */
        fVar25 = (float)SinPulseByMS(1000);
        fVar21 = fVar21 + -32.0 + fVar25 * 4.0;
      }
      uVar23 = RandomRangeFloat(0.0,360.0);
      uVar24 = RandomRangeFloat(10.0,100.0);
                    /* catch() { ... } // from try @ 00ac28cc with catch @ 00ac2ffc */
      ParticleSystem::Add(pPVar28._0_4_,fVar21,uVar23,uVar24,0,lVar15,0xa3,0);
    }
LAB_00ac300c:
    if (*(float *)(this + 0x12d4) == *(float *)(this + 0x12d8)) {
      if (*(float *)(this + 0x12d8) == -2.0) {
        if (*(short *)(this + 0x1a) == 0xe0a) {
                    /* catch() { ... } // from try @ 00ac29d4 with catch @ 00ac3034 */
          AVar3 = *pAVar1;
                    /* catch() { ... } // from try @ 00ac2a14 with catch @ 00ac3038 */
          pGVar16 = (GameLogicComponent *)GetGameLogic();
          if (((byte)AVar3 & 1) == 0) {
            local_94 = *(undefined4 *)(this + 0x1254);
                    /* try { // try from 00ac305c to 00bc3067 has its CatchHandler @ 00ac3220 */
            local_98 = *(undefined4 *)(this + 0x1250);
            FUN_010edbf8(&local_a0,"audio/clatter2.wav",auStack_a8);
            GameLogicComponent::PlayPositioned(pGVar16,&local_98,&local_a0);
            puVar17 = (undefined8 *)(local_a0 + -0x18);
            if (puVar17 != &DAT_016128d0) {
                    /* try { // try from 00ac3094 to 00bc30c3 has its CatchHandler @ 00ac30c8 */
              piVar19 = (int *)(local_a0 + -8);
              do {
                iVar11 = *piVar19;
                cVar5 = '\x01';
                bVar10 = (bool)ExclusiveMonitorPass(piVar19,0x10);
                if (bVar10) {
                  *piVar19 = iVar11 + -1;
                  cVar5 = ExclusiveMonitorsStatus();
                }
              } while (cVar5 != '\0');
LAB_00ac327c:
              if (iVar11 < 1) {
                operator_delete(puVar17);
                    /* try { // try from 00ac328c to 00bc3297 has its CatchHandler @ 00ac3504 */
              }
            }
          }
          else {
            local_84 = *(undefined4 *)(this + 0x1254);
            local_88 = *(undefined4 *)(this + 0x1250);
            pIVar18 = (ItemInfoManager *)GetItemInfoManager();
            lVar15 = ItemInfoManager::GetItemByIDSafe(pIVar18,0xe0a);
            FUN_010f1568(&local_90,lVar15 + 0xb8);
            GameLogicComponent::PlayPositioned(pGVar16,&local_88,&local_90);
                    /* catch() { ... } // from try @ 00ac2a50 with catch @ 00ac3184 */
            puVar17 = (undefined8 *)(local_90 + -0x18);
            if (puVar17 != &DAT_016128d0) {
              piVar19 = (int *)(local_90 + -8);
              do {
                iVar11 = *piVar19;
                cVar5 = '\x01';
                bVar10 = (bool)ExclusiveMonitorPass(piVar19,0x10);
                if (bVar10) {
                  *piVar19 = iVar11 + -1;
                  cVar5 = ExclusiveMonitorsStatus();
                }
              } while (cVar5 != '\0');
              goto LAB_00ac327c;
            }
          }
        }
        *(undefined4 *)(this + 0x12d8) = 0x3f800000;
      }
      else {
        *(undefined4 *)(this + 0x12d8) = 0xc0000000;
                    /* try { // try from 00ac30c4 to 00bc3223 has its CatchHandler @ 00ac2764 */
        if (*(short *)(this + 0x1a) == 0xe0a) {
                    /* catch() { ... } // from try @ 00ac3094 with catch @ 00ac30c8 */
          AVar3 = *pAVar1;
          pGVar16 = (GameLogicComponent *)GetGameLogic();
                    /* catch() { ... } // from try @ 00ac2af0 with catch @ 00ac30d0 */
                    /* catch() { ... } // from try @ 00ac2b34 with catch @ 00ac30d4 */
                    /* catch() { ... } // from try @ 00ac2a88 with catch @ 00ac30d8 */
          if (((byte)AVar3 & 1) == 0) {
                    /* catch() { ... } // from try @ 00ac28fc with catch @ 00ac30dc */
                    /* catch() { ... } // from try @ 00ac2910 with catch @ 00ac30e0 */
            local_c4 = *(undefined4 *)(this + 0x1254);
            local_c8 = *(undefined4 *)(this + 0x1250);
            pIVar18 = (ItemInfoManager *)GetItemInfoManager();
            lVar15 = ItemInfoManager::GetItemByIDSafe(pIVar18,0xe0a);
            FUN_010f1568(&local_d0,lVar15 + 0xb8);
            GameLogicComponent::PlayPositioned(pGVar16,&local_c8,&local_d0);
            puVar17 = (undefined8 *)(local_d0 + -0x18);
            if (puVar17 != &DAT_016128d0) {
              piVar19 = (int *)(local_d0 + -8);
              do {
                iVar11 = *piVar19;
                cVar5 = '\x01';
                bVar10 = (bool)ExclusiveMonitorPass(piVar19,0x10);
                if (bVar10) {
                  *piVar19 = iVar11 + -1;
                  cVar5 = ExclusiveMonitorsStatus();
                }
              } while (cVar5 != '\0');
LAB_00ac329c:
                    /* try { // try from 00ac32a0 to 00bc32c7 has its CatchHandler @ 00ac350c */
              if (iVar11 < 1) {
                operator_delete(puVar17);
              }
            }
          }
          else {
            local_ac = *(undefined4 *)(this + 0x1254);
            local_b0 = *(undefined4 *)(this + 0x1250);
            FUN_010edbf8(&local_b8,"audio/clatter2.wav",auStack_c0);
            GameLogicComponent::PlayPositioned(pGVar16,&local_b0,&local_b8);
            puVar17 = (undefined8 *)(local_b8 + -0x18);
                    /* catch() { ... } // from try @ 00ac305c with catch @ 00ac3220 */
                    /* try { // try from 00ac3224 to 00bc328b has its CatchHandler @ 00ac3224
                       catch() { ... } // from try @ 00ac3224 with catch @ 00ac3224
                       catch() { ... } // from try @ 00ac33d8 with catch @ 00ac3224 */
            if (puVar17 != &DAT_016128d0) {
              piVar19 = (int *)(local_b8 + -8);
              do {
                iVar11 = *piVar19;
                cVar5 = '\x01';
                bVar10 = (bool)ExclusiveMonitorPass(piVar19,0x10);
                if (bVar10) {
                  *piVar19 = iVar11 + -1;
                  cVar5 = ExclusiveMonitorsStatus();
                }
              } while (cVar5 != '\0');
              goto LAB_00ac329c;
            }
          }
        }
      }
    }
    *(undefined4 *)(this + 0x12dc) = *(undefined4 *)(this + 0x12d4);
    *(undefined4 *)(this + 0x12e0) = *(undefined4 *)(this + 0x12d8);
    if (1.0 <= *(float *)(this + 0x12bc)) {
      *(float *)(this + 0x12bc) = *(float *)(this + 0x12bc) + -1.0;
      AVar3 = (AvatarRenderData)0x0;
      if ((byte)((char)*pAVar1 + 1U) < 4) {
        AVar3 = (AvatarRenderData)((char)*pAVar1 + 1);
      }
      *pAVar1 = AVar3;
    }
  }
LAB_00ac2a14:
                    /* try { // try from 00ac2a14 to 00bc2a27 has its CatchHandler @ 00ac3038 */
  if (lVar7 == local_78) {
    return;
  }
LAB_00ac32b0:
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
