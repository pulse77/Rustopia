/* WARNING: Removing unreachable block (ram,0x009580ac) */
/* WARNING: Removing unreachable block (ram,0x0095b6b4) */
/* WARNING: Removing unreachable block (ram,0x0095b590) */
/* WARNING: Removing unreachable block (ram,0x0095b650) */
/* WARNING: Removing unreachable block (ram,0x0095b610) */
/* WARNING: Removing unreachable block (ram,0x0095b208) */
/* WARNING: Removing unreachable block (ram,0x0095b5b0) */
/* WARNING: Removing unreachable block (ram,0x0095b5f0) */
/* WARNING: Removing unreachable block (ram,0x0095b6f8) */
/* WARNING: Removing unreachable block (ram,0x0095b73c) */
/* WARNING: Removing unreachable block (ram,0x0095b630) */
/* WARNING: Removing unreachable block (ram,0x0095b5d0) */
/* WARNING: Removing unreachable block (ram,0x0095b670) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Particle::Update() */
void __thiscall Particle::Update(Particle *this)
{
  int iVar1;
  byte bVar2;
  char cVar3;
  long lVar4;
  bool bVar5;
  bool bVar6;
  bool bVar7;
  int iVar8;
  long lVar9;
  NetObjectManager *pNVar10;
  NetAvatar *pNVar11;
  WorldTileMap *pWVar12;
  Tile *this_00;
  GameLogicComponent *pGVar13;
  undefined8 *puVar14;
  long lVar15;
  uint uVar16;
  int iVar17;
  Particle *pPVar18;
  int *piVar19;
  undefined4 uVar20;
  int iVar21;
  Particle *pPVar22;
  float fVar23;
  undefined4 uVar24;
  undefined8 uVar25;
  undefined8 uVar26;
  ulong uVar27;
  undefined8 uVar28;
  float fVar29;
  float fVar30;
  float fVar31;
  float fVar32;
  Particle *pPVar38;
  float fVar33;
  float fVar34;
  ParticleSystem *pPVar39;
  float fVar35;
  float fVar36;
  float fVar37;
  undefined4 local_34c;
  undefined4 local_348;
  undefined1 auStack_340 [8];
  long local_338;
  undefined4 local_330;
  undefined4 local_32c;
  undefined4 local_328;
  undefined4 local_324;
  undefined1 auStack_320 [8];
  long local_318;
  undefined4 local_310;
  undefined4 local_30c;
  undefined1 auStack_308 [8];
  long local_300;
  undefined4 local_2f8;
  undefined4 local_2f4;
  undefined1 auStack_2f0 [8];
  long local_2e8;
  undefined4 local_2e0;
  undefined4 local_2dc;
  undefined1 auStack_2d8 [8];
  long local_2d0;
  undefined4 local_2c8;
  undefined4 local_2c4;
  undefined1 auStack_2c0 [8];
  long local_2b8;
  undefined4 local_2b0;
  undefined4 local_2ac;
  undefined1 auStack_2a8 [8];
  long local_2a0;
  undefined4 local_298;
  undefined4 local_294;
  float local_284;
  float local_280;
  float local_278;
  undefined4 local_270;
  undefined4 local_26c;
  undefined8 local_268;
  float local_260;
  float fStack_25c;
  undefined8 local_258;
  float local_250;
  float local_24c;
  undefined8 local_248;
  undefined4 local_240;
  float local_23c;
  undefined1 auStack_238 [8];
  long local_230;
  undefined4 local_228;
  undefined4 local_224;
  undefined8 local_220;
  undefined4 local_218;
  undefined4 local_214;
  undefined1 auStack_210 [8];
  long local_208;
  undefined4 local_200;
  undefined4 local_1fc;
  undefined1 auStack_1f8 [8];
  long local_1f0;
  undefined4 local_1e8;
  undefined4 local_1e4;
  undefined1 auStack_1e0 [8];
  long local_1d8;
  undefined4 local_1d0;
  undefined4 local_1cc;
  undefined1 auStack_1c8 [8];
  long local_1c0;
  undefined4 local_1b8;
  undefined4 local_1b4;
  undefined8 local_1b0;
  undefined4 local_1a8;
  undefined4 local_1a4;
  undefined1 auStack_1a0 [8];
  long local_198;
  undefined8 local_190;
  undefined1 auStack_188 [8];
  long local_180;
  undefined8 local_178;
  undefined1 auStack_170 [8];
  long local_168;
  undefined8 local_160;
  undefined1 auStack_158 [8];
  long local_150;
  undefined8 local_148;
  undefined1 auStack_140 [8];
  long local_138;
  undefined4 local_130;
  undefined4 local_12c;
  undefined4 local_128;
  undefined4 local_124;
  undefined4 local_120;
  undefined4 local_11c;
  undefined8 local_118;
  undefined4 local_110;
  undefined4 local_10c;
  undefined4 local_108;
  undefined4 local_104;
  undefined4 local_100;
  undefined4 local_fc;
  undefined8 local_f8;
  undefined4 local_f0;
  undefined4 local_ec;
  undefined1 auStack_e8 [8];
  long local_e0;
  undefined4 local_d8;
  undefined4 local_d4;
  undefined4 local_d0;
  undefined4 local_cc;
  float local_c8;
  float fStack_c4;
  float local_c0;
  float fStack_bc;
  undefined8 local_b8;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined4 local_a0 [2];
  long local_98;
  lVar4 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  lVar9 = GetBaseApp();
                    /* WARNING: Load size is inaccurate */
  uVar16 = *(uint *)(this + 8);
  pPVar38._0_4_ = *(Particle **)(this + 0xc);
  fVar30 = (float)*(int *)(lVar9 + 0x308) / 1000.0;
  if ((int)uVar16 < 0x36) {
    if (uVar16 != 0x14) {
      if (uVar16 == 0x1c) goto LAB_0095630c;
LAB_009562ec:
      pPVar38._0_4_ = (Particle *)((float)pPVar38._0_4_ + fVar30 * *(float *)(this + 0x14));
                    /* WARNING: Store size is inaccurate */
      *(Particle **)(this + 0xc) = pPVar38._0_4_;
      *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar30 * *(float *)(this + 0x18);
      goto LAB_0095630c;
    }
    if (*(int *)(this + 0x34) < 1) goto LAB_009562ec;
    fVar31 = *(float *)(this + 0x28) - fVar30;
    *(float *)(this + 0x28) = fVar31;
switchD_00956338_caseD_14:
    if (0 < *(int *)(this + 0x34)) {
      fVar31 = fVar30 + fVar31;
      *(int *)(this + 0x34) = *(int *)(this + 0x34) - (int)(fVar30 * 1000.0);
      *(float *)(this + 0x28) = fVar31;
      goto switchD_00956338_caseD_f;
    }
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 10.0);
    SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30 * 10.0);
    if (*(float *)(this + 0x28) <= 0.5) {
      fVar31 = *(float *)(this + 0x20) - fVar30;
      *(float *)(this + 0x20) = fVar31;
      if (fVar31 < 0.0) {
        *(undefined4 *)(this + 0x28) = 0;
      }
      fVar31 = *(float *)(this + 0x24) - fVar30;
    }
    else {
      fVar31 = fVar30 + *(float *)(this + 0x20);
      if (1.0 < fVar31) {
        fVar31 = 1.0;
      }
      *(float *)(this + 0x20) = fVar31;
      fVar31 = fVar30 + fVar30 + *(float *)(this + 0x24);
    }
    *(float *)(this + 0x24) = fVar31;
LAB_00956514:
    fVar31 = 180.0;
    goto LAB_0095651c;
  }
  if ((uVar16 != 0x36) && (uVar16 != 0x74)) {
    if ((uVar16 != 0xd5) || (*(float *)(this + 0x20) <= 0.0)) goto LAB_009562ec;
    fVar31 = *(float *)(this + 0x28) - fVar30;
    *(float *)(this + 0x28) = fVar31;
switchD_00956338_caseD_d5:
    if (*(float *)(this + 0x20) <= 0.0) {
      fVar23 = fVar30;
      if (fVar31 <= 1.0) {
        fVar23 = -fVar30;
      }
      fVar23 = fVar23 + *(float *)(this + 0x24);
      if (1.0 < fVar23) {
        fVar23 = 1.0;
      }
      *(float *)(this + 0x24) = fVar23;
      *(float *)(this + 0x18) = fVar30 * 150.0 + *(float *)(this + 0x18);
      SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 100.0);
      if (0.0 < *(float *)(this + 0x18)) {
        TurnAngleToward_Degrees((float *)(this + 0x1c),90.0,fVar30 * *(float *)(this + 0x18) * 1.5);
      }
      goto LAB_0095b250;
    }
    fVar31 = fVar30 + fVar31;
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    *(float *)(this + 0x28) = fVar31;
    goto switchD_00956338_caseD_f;
  }
LAB_0095630c:
  pPVar22 = this + 0x28;
  fVar31 = *(float *)pPVar22 - fVar30;
  *(float *)pPVar22 = fVar31;
  switch(uVar16) {
  case 1:
  case 0x111:
    fVar30 = fVar30 * 360.0 + *(float *)(this + 0x1c);
    if (360.0 <= fVar30) {
      fVar30 = fVar30 + -360.0;
    }
    *(float *)(this + 0x1c) = fVar30;
    *(int *)(this + 0x34) = 8 - (int)(fVar31 * 8.0 + fVar31 * 8.0);
    break;
  case 2:
    fVar23 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    fVar31 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar31 = fVar23;
    }
    *(float *)(this + 0x1c) = fVar31;
    *(float *)(this + 0x24) =
         *(float *)(this + 0x24) +
         fVar30 * *(float *)(this + 0x20) + fVar30 * *(float *)(this + 0x20);
    break;
  case 3:
    fVar31 = fVar30 + *(float *)(this + 0x24);
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -0.1;
    *(float *)(this + 0x24) = fVar31;
    if (0.5 < fVar31) {
      fVar23 = -0.5;
      goto LAB_00956348;
    }
    break;
  case 4:
    *(float *)(this + 0x18) = fVar30 * 50.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    break;
  case 5:
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    fVar31 = *(float *)(this + 0x20) + fVar30 / -3.0;
    fVar30 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar30 = fVar23;
    }
    if (360.0 <= fVar30) {
      fVar30 = fVar30 + -360.0;
    }
    *(float *)(this + 0x1c) = fVar30;
    *(float *)(this + 0x20) = fVar31;
    if (0.0 < fVar31) break;
    *(undefined4 *)pPVar22 = 0;
    goto LAB_0095b25c;
  case 6:
    if (0.1 <= fVar31) {
      fVar23 = *(float *)(this + 0x24);
      *(undefined4 *)(this + 0x20) = 0x3f800000;
      fVar31 = fVar30 * 5.0;
    }
    else {
      fVar31 = fVar30 * 5.0;
      *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar31;
      fVar23 = *(float *)(this + 0x24);
    }
    goto LAB_00956348;
  case 7:
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x20);
    fVar31 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar31 = fVar23;
    }
    if (360.0 <= fVar31) {
      fVar31 = fVar31 + -360.0;
    }
    *(float *)(this + 0x1c) = fVar31;
    fVar23 = (fVar31 * 3.14159) / 180.0;
    fVar31 = cosf(fVar23);
    *(float *)(this + 0x14) = fVar31 * 60.0;
    fVar31 = sinf(fVar23);
    fVar23 = *(float *)(this + 0x24);
    *(float *)(this + 0x18) = fVar31 * 60.0;
    *(float *)(this + 0x24) = fVar23 - fVar30;
    if (fVar23 - fVar30 < 0.1) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 8:
    goto LAB_00959fcc;
  case 9:
    fVar29 = *(float *)(this + 0x24);
    fVar23 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    fVar31 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar31 = fVar23;
    }
    *(float *)(this + 0x24) = fVar29 - fVar30;
    *(float *)(this + 0x1c) = fVar31;
    if (fVar29 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    *(float *)(this + 0x14) = (1.0 - fVar30) * *(float *)(this + 0x14);
    *(float *)(this + 0x18) = (1.0 - fVar30) * *(float *)(this + 0x18);
    break;
  case 10:
  case 0x34:
  case 0x3d:
  case 0x3f:
  case 0x67:
  case 0x6d:
  case 0x6e:
  case 0x81:
  case 0x83:
  case 0x8b:
  case 0xe5:
  case 0xf6:
  case 0xf8:
  case 0xfb:
  case 0x11b:
  case 0x12a:
  case 0x12f:
  case 0x132:
    fVar31 = *(float *)(this + 0x24);
    fVar23 = -5.0;
    goto LAB_00956344;
  case 0xb:
  case 0x8c:
  case 0xf9:
  case 0xfc:
  case 0x11c:
  case 0x133:
    fVar31 = *(float *)(this + 0x20) + fVar30 * -6.0;
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar31;
    if (fVar31 < 0.0) {
      *(undefined4 *)(this + 8) = 0;
    }
    break;
  case 0xc:
  case 0x3c:
    fVar31 = *(float *)(this + 0x24);
    *(float *)(this + 0x24) = fVar31 - fVar30;
    if (fVar31 - fVar30 < 0.1) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xd:
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,(int)*(float *)(this + 0x24));
    *(float *)(this + 0x20) = fVar30 * 80.0 + *(float *)(this + 0x20);
    if (lVar9 == 0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    fVar31 = *(float *)(lVar9 + 0x10);
    fVar23 = *(float *)(lVar9 + 0x14);
    fVar32 = *(float *)(this + 0x2c);
    fVar29 = 1.0 - *(float *)(this + 0x28) * 0.5;
    fVar35 = *(float *)(lVar9 + 8);
    fVar36 = *(float *)(lVar9 + 0xc);
    fVar37 = *(float *)(this + 0x30);
    fVar34 = *(float *)(this + 0x1c) + fVar30 * 360.0 * (fVar29 + 1.0);
    fVar30 = fVar34 + -360.0;
    if (fVar34 <= 360.0) {
      fVar30 = fVar34;
    }
    *(float *)(this + 0x1c) = fVar30;
    fVar34 = (fVar30 * 3.14159) / 180.0;
    fVar33 = (0.5 - ABS(fVar29 + -0.5)) * 90.0;
    fVar30 = cosf(fVar34);
    *(float *)(this + 0xc) =
         (fVar31 * 0.5 + fVar35) * fVar29 + fVar32 * (1.0 - fVar29) + fVar30 * fVar33;
    fVar30 = sinf(fVar34);
    *(float *)(this + 0x10) =
         (fVar23 * 0.5 + fVar36) * fVar29 + fVar37 * (1.0 - fVar29) + fVar33 * fVar30;
    break;
  case 0xe:
  case 0x11:
  case 0xdc:
  case 0x10f:
    fVar23 = (float)SinPulseByCustomTimerMS(0x5dc,(int)(fVar31 * 1000.0));
    fVar31 = 0.01;
    if (fVar23 != 0.0) {
      fVar31 = fVar23;
    }
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar30 + *(float *)(this + 0x24);
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    local_270 = *(undefined4 *)(this + 0xc);
    local_26c = *(undefined4 *)(this + 0x10);
    pNVar11 = (NetAvatar *)NetObjectManager::GetObjectByWorldPos(pNVar10,&local_270);
    if (pNVar11 != (NetAvatar *)0x0) {
      iVar17 = *(int *)(this + 8);
      if (iVar17 == 0x11) {
        if (*(int *)(pNVar11 + 0x30) != *(int *)(this + 0x38)) {
LAB_0095a3a4:
          NetAvatar::OnBadSmell(pNVar11);
        }
      }
      else if (iVar17 != 0x10f) {
        if (iVar17 != 0xdc) goto LAB_0095a3a4;
        NetAvatar::OnGoodSmell(pNVar11);
      }
    }
    break;
  default:
    goto switchD_00956338_caseD_f;
  case 0x10:
  case 0x109:
    fVar31 = *(float *)(this + 0x20);
    fVar23 = -10.0;
    goto LAB_00956f44;
  case 0x12:
  case 0x66:
  case 0x6b:
    fVar23 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    *(float *)(this + 0x1c) = fVar23;
    if (0.02 < fVar31) {
      uVar24 = RandomRangeFloat(0.01,fVar31 * 0.5);
      fVar23 = *(float *)(this + 0x1c);
      *(undefined4 *)(this + 0x20) = uVar24;
    }
    if (fVar23 < 0.0) {
      *(float *)(this + 0x1c) = fVar23 + 360.0;
    }
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 20.0);
    if (*(int *)(this + 0x34) == 0) {
      fVar31 = *(float *)(this + 0x18);
      fVar23 = fVar30 * -30.0;
      goto LAB_009590f8;
    }
    break;
  case 0x13:
    fVar30 = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x14:
    goto switchD_00956338_caseD_14;
  case 0x16:
  case 0x17:
    fVar31 = *(float *)(this + 0x20) + fVar30 / -3.0;
    *(float *)(this + 0x20) = fVar31;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar30 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    fVar23 = fVar30 + 360.0;
    if (0.0 <= fVar30) {
      fVar23 = fVar30;
    }
    goto LAB_00959190;
  case 0x18:
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 10.0);
    SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30 * 10.0);
    *(float *)(this + 0x18) = fVar30 * 60.0 + *(float *)(this + 0x18);
    fVar31 = (float)RandomRangeFloat(-100.0,100.0);
    fVar23 = *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31 + fVar23;
    fVar31 = *(float *)(this + 0x1c) + fVar30 * (fVar31 + fVar23);
    *(float *)(this + 0x1c) = fVar31;
    if (360.0 <= fVar31) {
      do {
        fVar31 = fVar31 + -360.0;
      } while (360.0 <= fVar31);
      *(float *)(this + 0x1c) = fVar31;
    }
    if (fVar31 < 0.0) {
      do {
        fVar31 = fVar31 + 360.0;
      } while (fVar31 < 0.0);
      *(float *)(this + 0x1c) = fVar31;
    }
    fVar30 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x19:
    fVar31 = *(float *)(this + 0x20) - (fVar30 + fVar30);
    fVar30 = *(float *)(this + 0x24) - (fVar30 + fVar30);
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar30;
    if ((fVar31 <= 0.0) || (fVar30 <= 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x1a:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -2.0;
    *(float *)(this + 0x24) = fVar31;
    goto joined_r0x009585ec;
  case 0x1b:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.25;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar31 = 200.0;
    goto LAB_009590f0;
  case 0x1c:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 < 0.2) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x20);
    *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar30 * *(float *)(this + 0x18);
    *(float *)(this + 0x1c) = fVar23;
    *(float *)(this + 0x20) = fVar30 * 360.0 + *(float *)(this + 0x20);
    if (360.0 < fVar23) {
      do {
        fVar23 = fVar23 + -360.0;
      } while (360.0 < fVar23);
      *(float *)(this + 0x1c) = fVar23;
    }
    fVar29 = *(float *)(this + 0x14);
    fVar30 = cosf((fVar23 * 3.1415927) / 180.0);
    fVar30 = fVar30 * (1.0 - fVar31);
    fVar31 = 20.0;
    goto LAB_00958340;
  case 0x1e:
  case 0x108:
    if (fVar31 <= 0.25) {
      *(undefined4 *)(this + 0x14) = 0;
      *(undefined4 *)(this + 0x18) = 0;
      *(undefined4 *)(this + 0x34) = 1;
      *(float *)(this + 0x24) = *(float *)(this + 0x24) + fVar30 * -4.0;
      uVar24 = RandomRangeFloat(0.0,360.0);
      *(undefined4 *)(this + 0x1c) = uVar24;
    }
    break;
  case 0x1f:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 < 0.2) {
      *(undefined4 *)pPVar22 = 0;
    }
    *(float *)(this + 0x14) = *(float *)(this + 0x14) + fVar30 * *(float *)(this + 0x20);
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -10.0;
    fVar31 = (float)RandomRangeFloat(-20.0,20.0);
    fVar30 = *(float *)(this + 0x20) + fVar30 * fVar31;
    *(float *)(this + 0x20) = fVar30;
    if (-20.0 <= fVar30) {
      if (20.0 < fVar30) {
        *(undefined4 *)(this + 0x20) = 0x41a00000;
      }
    }
    else {
      *(undefined4 *)(this + 0x20) = 0xc1a00000;
    }
    break;
  case 0x20:
  case 0x62:
    fVar23 = fVar30 + *(float *)(this + 0x24);
    fVar31 = *(float *)(this + 0x20) - fVar30;
    if (*(float *)(this + 0x20) - fVar30 <= 0.0) {
      fVar31 = 0.0;
    }
    goto LAB_0095929c;
  case 0x21:
    pWVar12 = (WorldTileMap *)GetTileMap();
    local_328 = *(undefined4 *)(this + 0xc);
    local_324 = *(undefined4 *)(this + 0x10);
    lVar9 = WorldTileMap::GetTileAtWorldPos(pWVar12,&local_328);
    if ((lVar9 == 0) || ((*(byte *)(lVar9 + 9) >> 2 & 1) == 0)) {
      *(undefined4 *)pPVar22 = 0;
    }
LAB_00959fcc:
    *(float *)(this + 0x20) = fVar30 * 0.15 + *(float *)(this + 0x20);
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -20.0;
    if (*(float *)(this + 0x24) <= *(float *)(this + 0xc)) {
      *(float *)(this + 0x14) = *(float *)(this + 0x14) - fVar30 * 12.0;
    }
    else {
      *(float *)(this + 0x14) = fVar30 * 12.0 + *(float *)(this + 0x14);
    }
    break;
  case 0x23:
  case 0xa7:
  case 0xe9:
  case 0x118:
  case 0x125:
  case 0x127:
    local_240 = *(undefined4 *)(this + 0x14);
    local_23c = fVar30 * 120.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x18) = local_23c;
    local_248 = 0;
    uVar24 = AngleBetweenPointsInDegrees(&local_240,&local_248);
    *(undefined4 *)(this + 0x1c) = uVar24;
    break;
  case 0x25:
    local_1a8 = *(undefined4 *)(this + 0x14);
    local_1a4 = *(undefined4 *)(this + 0x18);
    local_1b0 = 0;
    uVar24 = AngleBetweenPointsInDegrees(&local_1a8,&local_1b0);
    *(undefined4 *)(this + 0x1c) = uVar24;
    fVar30 = fVar30 * 80.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x18) = fVar30;
    if (0.0 < fVar30) {
      *(undefined4 *)(this + 0x28) = 0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_1b8 = *(undefined4 *)(this + 0xc);
      local_1b4 = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_1c0,"audio/fire_pop.wav",auStack_1c8);
      GameLogicComponent::PlayPositioned(pGVar13,&local_1b8,&local_1c0);
      if ((undefined8 *)(local_1c0 + -0x18) != &DAT_016128d0) {
        piVar19 = (int *)(local_1c0 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar17 < 1) {
          operator_delete((undefined8 *)(local_1c0 + -0x18));
        }
      }
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,0x3f800000
                          ,0,lVar9 + 200,1,0);
      iVar17 = *(int *)(this + 0x34);
      iVar8 = 0x20;
      do {
        if (iVar17 == 3) {
          uVar24 = RandomRange(0,3);
          *(undefined4 *)(this + 0x34) = uVar24;
        }
        lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
        pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
        uVar24 = *(undefined4 *)(this + 0x10);
        uVar25 = RandomRangeFloat(0.0,360.0);
        ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,(float)*(int *)(this + 0x34),0,lVar9 + 200,
                            0x29,0);
        iVar8 = iVar8 + -1;
      } while (iVar8 != 0);
      iVar8 = 0x10;
      do {
        if (iVar17 == 3) {
          uVar24 = RandomRange(0,3);
          *(undefined4 *)(this + 0x34) = uVar24;
        }
        lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
        pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
        uVar24 = *(undefined4 *)(this + 0x10);
        uVar25 = RandomRangeFloat(0.0,360.0);
        ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,(float)-*(int *)(this + 0x34),0,lVar9 + 200,
                            0x29,0);
        iVar8 = iVar8 + -1;
      } while (iVar8 != 0);
    }
    break;
  case 0x29:
    local_218 = *(undefined4 *)(this + 0x14);
    pPVar38 = this + 0x18;
    local_214 = *(undefined4 *)pPVar38;
    local_220 = 0;
    uVar24 = AngleBetweenPointsInDegrees(&local_218,&local_220);
    *(undefined4 *)(this + 0x1c) = uVar24;
    *(float *)pPVar38 = fVar30 * 80.0 + *(float *)pPVar38;
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 50.0);
    SetFloatWithTarget((float *)pPVar38,0.0,fVar30 * 50.0);
    fVar31 = *(float *)(this + 0x20) - fVar30 * 0.5;
    fVar30 = *(float *)(this + 0x24) - fVar30 * 0.5;
    if (fVar31 <= 0.0) {
      fVar31 = 0.0;
    }
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x2a:
  case 0x2d:
  case 0xc3:
  case 0xe1:
    if (fVar31 < 5.0) {
      fVar31 = *(float *)(this + 0x24) + fVar30 / -5.0;
      fVar30 = *(float *)(this + 0x20) + fVar30 / -10.0;
      *(float *)(this + 0x20) = fVar30;
      *(float *)(this + 0x24) = fVar31;
      if ((fVar30 <= 0.0) || (fVar31 <= 0.0)) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
    }
    break;
  case 0x2b:
  case 0x37:
  case 0x5e:
  case 0xed:
  case 0xf2:
  case 0xf3:
  case 0x103:
  case 0x113:
    goto switchD_00956338_caseD_2b;
  case 0x2f:
    fVar31 = fVar30 * 100.0;
    if (*(int *)(this + 0x34) != 1) {
      fVar31 = -(fVar30 * 100.0);
    }
    fVar31 = *(float *)(this + 0x24) + fVar31;
    fVar23 = fVar31 + 360.0;
    if (0.0 <= fVar31) {
      fVar23 = fVar31;
    }
    if (360.0 <= fVar23) {
      fVar23 = fVar23 + -360.0;
    }
    *(float *)(this + 0x24) = fVar23;
    fVar31 = (fVar23 * 3.1415927) / 180.0;
    fVar23 = cosf(fVar31);
    fVar32 = *(float *)(this + 0x20);
    fVar23 = fVar23 * fVar32;
    *(float *)(this + 0x14) = fVar23;
    fVar29 = sinf(fVar31);
    fVar31 = *(float *)(this + 0x1c);
    *(float *)(this + 0x18) = fVar29 * fVar32;
    fVar23 = fVar30 * fVar23 * 8.0;
LAB_00959928:
    *(float *)(this + 0x1c) = fVar31 + fVar23;
    break;
  case 0x31:
  case 0x106:
    fVar31 = fVar30 * 8.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31;
    if ((0.0 < fVar31) && (fVar31 < 5.0)) goto switchD_00956338_caseD_c1;
    if ((5.0 <= fVar31) &&
       (fVar30 = *(float *)(this + 0x24) + fVar30 * -2.0, *(float *)(this + 0x24) = fVar30,
       fVar30 < 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x32:
    fVar23 = fVar30 + fVar30 + *(float *)(this + 0x20);
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -5.0;
    if (1.0 < fVar23) {
      fVar23 = 1.0;
    }
    *(float *)(this + 0x20) = fVar23;
    if (1.0 <= fVar31) {
      *(undefined4 *)(this + 0x24) = 0;
    }
    else {
      fVar30 = fVar30 + *(float *)(this + 0x24);
      *(float *)(this + 0x24) = fVar30;
      while (0.05 < fVar30) {
        *(float *)(this + 0x24) = fVar30 + -0.05;
        lVar9 = GetWorldRenderer();
        fVar23 = *(float *)(this + 0xc);
        fVar30 = (float)RandomRangeFloat(-8.0,8.0);
        fVar29 = *(float *)(this + 0x10);
        fVar31 = (float)RandomRangeFloat(-8.0,8.0);
        ParticleSystem::Add((ParticleSystem *)(fVar23 + fVar30),fVar29 + fVar31,0,0x3f800000,0,
                            lVar9 + 200,2,0);
        fVar30 = *(float *)(this + 0x24);
      }
    }
    break;
  case 0x33:
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 50.0);
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -100.0;
    TurnAngleToward_Degrees((float *)(this + 0x1c),0.0,fVar30 * 50.0);
    fVar31 = fVar30 + fVar30 + *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31;
    if (1.0 <= fVar31) {
      do {
        fVar31 = fVar31 + -1.0;
      } while (1.0 <= fVar31);
      *(float *)(this + 0x20) = fVar31;
    }
    fVar30 = *(float *)(this + 0x24) + fVar30 * -0.2;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x35:
  case 0x3e:
    fVar23 = *(float *)(this + 0x24);
    fVar31 = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar23 - fVar30;
    *(float *)(this + 0x18) = fVar30 * 60.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    if ((fVar31 < 0.0) || (fVar23 - fVar30 < 0.0)) {
      *(undefined4 *)(this + 8) = 0;
    }
    break;
  case 0x36:
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    lVar9 = GameLogicComponent::GetTileMap(pGVar13);
    iVar17 = *(int *)(lVar9 + 8);
    iVar8 = *(int *)(lVar9 + 0xc);
    fVar31 = *(float *)(this + 0x1c) + fVar30 * (5.0 - *(float *)(this + 0x28)) * 30.0;
    *(float *)(this + 0x1c) = fVar31;
    if (360.0 <= fVar31) {
      do {
        fVar31 = fVar31 + -360.0;
      } while (360.0 <= fVar31);
      *(float *)(this + 0x1c) = fVar31;
    }
    fVar29 = *(float *)(this + 0x24);
    fVar23 = fVar29;
    if ((fVar29 < 0.0) && (fVar23 = 0.0, 2.0 < *(float *)(this + 0x28))) {
      *(undefined4 *)pPVar22 = 0x40000000;
    }
    fVar34 = ((float)iVar17 * 32.0 + 0.0) * 0.5;
    fVar32 = (fVar31 * 3.14159) / 180.0;
    fVar31 = cosf(fVar32);
    *(float *)(this + 0xc) = fVar34 + fVar23 * fVar34 * fVar31;
    fVar31 = sinf(fVar32);
    *(float *)(this + 0x10) = (float)iVar8 * 32.0 * 0.25 + fVar23 * fVar34 * fVar31;
    *(float *)(this + 0x20) = fVar30 / 3.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar29 + fVar30 / -5.0;
    break;
  case 0x38:
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    fVar31 = (float)RandomRangeFloat(-100.0,100.0);
    fVar23 = *(float *)(this + 0x20);
    fVar31 = *(float *)(this + 0x24) + fVar30 * fVar31;
    if (fVar31 <= -360.0) {
      fVar31 = -360.0;
    }
    fVar29 = fVar30 * 3.0;
    if (*(float *)(this + 0x28) <= 1.0) {
      fVar29 = fVar30 * -3.0;
    }
    if (360.0 < fVar31) {
      fVar31 = 360.0;
    }
    *(float *)(this + 0x20) = fVar23 + fVar29;
    *(float *)(this + 0x24) = fVar31;
    if (fVar23 + fVar29 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x39:
  case 0x8e:
  case 0x12d:
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
switchD_00956338_caseD_2b:
    fVar23 = *(float *)(this + 0x24) + fVar30 * -2.5;
    *(float *)(this + 0x20) = fVar30 * 5.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar23;
    if (0.0 <= fVar23) {
      if (0.2 <= fVar31) goto switchD_00956338_caseD_f;
    }
    else {
      *(undefined4 *)pPVar22 = 0;
    }
    *(undefined8 *)(this + 0x14) = 0xc270000000000000;
    break;
  case 0x3a:
    fVar31 = *(float *)(this + 0x20) + fVar30 * -3.0;
    fVar30 = *(float *)(this + 0x24) + fVar30 * -1.5;
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar30;
    if ((fVar30 < 0.0) || (fVar31 < 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x3b:
    fVar31 = *(float *)(this + 0x20) + fVar30 * -0.25;
    fVar23 = fVar30 + *(float *)(this + 0x24);
    if (1.0 < fVar23) {
      fVar23 = 1.0;
    }
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar23;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    *(float *)(this + 0x1c) = fVar30 * 180.0 + *(float *)(this + 0x1c);
    fVar31 = (float)RandomRangeFloat(fVar30 * -20.0,fVar30 * 20.0);
    *(float *)(this + 0x14) = fVar31 + *(float *)(this + 0x14);
    fVar31 = (float)RandomRangeFloat(fVar30 * -6.0,fVar30 * 12.0);
    fVar23 = *(float *)(this + 0x18);
    goto LAB_009590f8;
  case 0x40:
    goto switchD_00956338_caseD_40;
  case 0x41:
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    *(float *)(this + 0x18) = fVar30 * 60.0 + *(float *)(this + 0x18);
    break;
  case 0x44:
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar30 * 5.0 + *(float *)(this + 0x20);
    if (fVar31 < 0.2) {
      *(undefined8 *)(this + 0x14) = 0xc270000000000000;
      fVar30 = *(float *)(this + 0x24) - fVar30 * 5.0;
      *(float *)(this + 0x24) = fVar30;
      if (fVar30 < 0.0) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x45:
    *(float *)(this + 0x24) = fVar30 * 4.0 + *(float *)(this + 0x24);
    break;
  case 0x46:
    *(float *)(this + 0x24) = *(float *)(this + 0x24) - fVar30;
    goto LAB_00959acc;
  case 0x47:
    if (fVar31 < 0.2) {
      uVar24 = *(undefined4 *)(this + 0x10);
      uVar25 = RandomRangeFloat(0.0,360.0);
      Init(pPVar38._0_4_,uVar24,uVar25,0,0,this,0x23,0);
    }
    break;
  case 0x48:
    *(float *)(this + 0x20) = fVar30 * 2.5 + *(float *)(this + 0x20);
    if (fVar31 < 0.7) {
      if ((*(float *)(this + 0x24) < 1.0) && (0 < *(int *)(this + 0x34))) {
        *(undefined4 *)(this + 0x24) = 0x40000000;
        fVar30 = (float)RandomRangeFloat(15.0,40.0);
        fVar23 = *(float *)(this + 0xc);
        fVar32 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
        fVar31 = cosf(fVar32);
        fVar29 = *(float *)(this + 0x10);
        pPVar39._0_4_ = (ParticleSystem *)(fVar23 + fVar30 * fVar31);
        fVar31 = sinf(fVar32);
        fVar29 = fVar29 + fVar30 * fVar31;
        fVar30 = (float)RandomRangeFloat(-20.0,20.0);
        *(float *)(this + 0x1c) = fVar30 + *(float *)(this + 0x1c);
        iVar17 = Random(5);
        if (iVar17 == 1) {
          pGVar13 = (GameLogicComponent *)GetGameLogic();
          local_160._0_4_ = pPVar39._0_4_;
          local_160._4_4_ = fVar29;
          FUN_010edbf8(&local_168,"audio/firework2.wav",auStack_170);
          GameLogicComponent::PlayPositioned(pGVar13,&local_160,&local_168);
          puVar14 = (undefined8 *)(local_168 + -0x18);
          if (puVar14 != &DAT_016128d0) {
            piVar19 = (int *)(local_168 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
LAB_0095b6c0:
            if (iVar17 < 1) {
              operator_delete(puVar14);
            }
          }
        }
        else if (iVar17 == 0) {
          pGVar13 = (GameLogicComponent *)GetGameLogic();
          local_148._0_4_ = pPVar39._0_4_;
          local_148._4_4_ = fVar29;
          FUN_010edbf8(&local_150,"audio/firework1.wav",auStack_158);
          GameLogicComponent::PlayPositioned(pGVar13,&local_148,&local_150);
          puVar14 = (undefined8 *)(local_150 + -0x18);
          if (puVar14 != &DAT_016128d0) {
            piVar19 = (int *)(local_150 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            goto LAB_0095b6c0;
          }
        }
        lVar9 = GetWorldRenderer();
        iVar17 = *(int *)(this + 0x34);
        uVar24 = *(undefined4 *)(this + 0x1c);
        uVar25 = 0x48;
LAB_0095b384:
        ParticleSystem::Add(pPVar39._0_4_,fVar29,uVar24,(float)iVar17 + -1.0,0,lVar9 + 200,uVar25,0)
        ;
      }
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x49:
    goto switchD_00956338_caseD_49;
  case 0x4a:
  case 0x4b:
  case 0x4c:
  case 0xe0:
  case 0x107:
    fVar31 = *(float *)(this + 0x1c) + fVar30 * 0.5 * *(float *)(this + 0x24);
    fVar23 = fVar31 + 360.0;
    if (0.0 <= fVar31) {
      fVar23 = fVar31;
    }
    *(float *)(this + 0x1c) = fVar23;
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    if (fVar23 < 360.0) break;
    goto LAB_0095919c;
  case 0x4d:
    if ((fVar31 < 0.5) &&
       ((fVar30 = *(float *)(this + 0x24) + fVar30 * -2.0, *(float *)(this + 0x24) = fVar30,
        fVar30 <= 0.0 || (*(float *)(this + 0x20) <= 0.0)))) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x4e:
    fVar29 = *(float *)(this + 0x20);
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    *(float *)(this + 0x1c) = fVar23;
    fVar31 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar31 = fVar23;
    }
    *(float *)(this + 0x20) = fVar29 - fVar30;
    if ((fVar23 < 0.0) || (360.0 <= fVar31)) {
      if (360.0 <= fVar31) {
        fVar31 = fVar31 + -360.0;
      }
      *(float *)(this + 0x1c) = fVar31;
    }
    if (fVar29 - fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar30 = fVar30 * 20.0;
LAB_00959acc:
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30);
    SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30);
    break;
  case 0x4f:
    fVar30 = *(float *)(this + 0x20) + fVar30 * -0.5;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x50:
    fVar23 = *(float *)(this + 0x20) + fVar30 * -2.0;
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x20) = fVar23;
    *(float *)(this + 0x24) = fVar31;
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    if ((fVar23 <= 0.0) || (fVar31 <= 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x51:
    *(float *)(this + 0x18) = fVar30 * 160.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    break;
  case 0x52:
  case 0x10c:
    local_250 = -*(float *)(this + 0x14);
    local_24c = fVar30 * 100.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x18) = local_24c;
    local_258 = 0;
    fVar31 = (float)AngleBetweenPointsInDegrees(&local_250,&local_258);
    fVar23 = *(float *)(this + 0x20);
    if (fVar31 <= 45.0) {
      fVar31 = 45.0;
    }
    if (135.0 < fVar31) {
      fVar31 = 135.0;
    }
    *(float *)(this + 0x1c) = fVar31;
    *(float *)(this + 0x20) = fVar23 - fVar30;
    if (fVar23 - fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x53:
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
    if (lVar9 == 0) {
      *(undefined4 *)(this + 0x28) = 0;
      iVar17 = *(int *)(this + 0x34);
LAB_0095ae24:
      if (iVar17 == 0) {
        fVar31 = *(float *)(this + 0x28);
        *(float *)(this + 0x20) = fVar30 * 0.5 + *(float *)(this + 0x20);
        if (fVar31 <= 0.0) {
          if (*(int *)(this + 0x34) == 0) {
            pGVar13 = (GameLogicComponent *)GetGameLogic();
            local_330 = *(undefined4 *)(this + 0xc);
            local_32c = *(undefined4 *)(this + 0x10);
            FUN_010edbf8(&local_338,"audio/pop.wav",auStack_340);
            GameLogicComponent::PlayPositioned(pGVar13,&local_330,&local_338);
            if ((undefined8 *)(local_338 + -0x18) != &DAT_016128d0) {
              piVar19 = (int *)(local_338 + -8);
              do {
                iVar17 = *piVar19;
                cVar3 = '\x01';
                bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
                if (bVar5) {
                  *piVar19 = iVar17 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar17 < 1) {
                operator_delete((undefined8 *)(local_338 + -0x18));
              }
            }
            *(undefined4 *)(this + 0x34) = 1;
            *(undefined4 *)(this + 0x28) = 0x41000000;
            *(undefined8 *)(this + 0x20) = 0x3f8000003f800000;
          }
          break;
        }
        goto switchD_00956338_caseD_f;
      }
    }
    else {
      bVar2 = *(byte *)(lVar9 + 0xd9);
      fVar23 = *(float *)(lVar9 + 0x14) * 0.5 + *(float *)(lVar9 + 0xc) + -5.0;
      fVar31 = (*(float *)(lVar9 + 0x10) * 0.5 + *(float *)(lVar9 + 8) + 8.0) -
               (float)((uint)bVar2 << 4);
      *(float *)(this + 0xc) = fVar31;
      *(float *)(this + 0x10) = fVar23;
      *(float *)(this + 0xc) =
           fVar31 + *(float *)(lVar9 + 0x1664) * (float)(int)((uint)bVar2 * -2 + 1);
      *(float *)(this + 0x10) = *(float *)(lVar9 + 0x1668) + fVar23;
      iVar17 = *(int *)(this + 0x34);
      if (iVar17 < 1) goto LAB_0095ae24;
      if (bVar2 == 0) {
        iVar17 = 1;
      }
      else {
        iVar17 = 2;
      }
      *(int *)(this + 0x34) = iVar17;
    }
    fVar31 = *(float *)(this + 0x24);
    fVar23 = -0.125;
LAB_00956344:
    fVar23 = fVar30 * fVar23;
LAB_00956348:
    *(float *)(this + 0x24) = fVar31 + fVar23;
    break;
  case 0x54:
    fVar31 = *(float *)(this + 0x2c) - fVar30;
    *(float *)(this + 0x2c) = fVar31;
    if (fVar31 <= 0.0) {
      *(float *)(this + 0x2c) = fVar31 + 0.05;
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,0,0,
                          lVar9 + 200,0x55,0);
                    /* WARNING: Load size is inaccurate */
      pPVar38._0_4_ = *(Particle **)(this + 0xc);
    }
    pPVar22 = this + 0x10;
    local_110 = *(undefined4 *)(this + 0x20);
    local_10c = *(undefined4 *)(this + 0x24);
    local_118._4_4_ = *(undefined4 *)pPVar22;
    local_118._0_4_ = pPVar38._0_4_;
    for (fVar31 = (float)AngleBetweenPointsInDegrees(&local_110,&local_118); fVar31 < 0.0;
        fVar31 = fVar31 + 360.0) {
    }
    for (; 360.0 <= fVar31; fVar31 = fVar31 + -360.0) {
    }
    TurnAngleToward_Degrees((float *)(this + 0x1c),fVar31,fVar30 * 360.0 + fVar30 * 360.0);
    fVar30 = *(float *)(this + 0x28);
    if (0.0 < fVar30) {
      local_120 = *(undefined4 *)(this + 0xc);
      local_11c = *(undefined4 *)pPVar22;
      local_128 = *(undefined4 *)(this + 0x20);
      local_124 = *(undefined4 *)(this + 0x24);
      fVar31 = (float)CL_Vec2<float>::distance((CL_Vec2<float> *)&local_120,(CL_Vec2 *)&local_128);
      fVar31 = (1.0 / fVar30) * fVar31;
      fVar23 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
      fVar30 = cosf(fVar23);
      *(float *)(this + 0x14) = fVar31 * fVar30;
      fVar23 = sinf(fVar23);
      fVar30 = *(float *)(this + 0x28);
      *(float *)(this + 0x18) = fVar31 * fVar23;
    }
    if (fVar30 < 0.1) {
      *(undefined4 *)(this + 0x28) = 0;
      *(int *)(this + 0xc) = (int)*(undefined8 *)(this + 0x20);
      *(int *)pPVar22 = (int)((ulong)*(undefined8 *)(this + 0x20) >> 0x20);
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_130 = *(undefined4 *)(this + 0xc);
      local_12c = *(undefined4 *)pPVar22;
      FUN_010edbf8(&local_138,"audio/boom.wav",auStack_140);
      GameLogicComponent::PlayPositioned(pGVar13,&local_130,&local_138);
      if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
        piVar19 = (int *)(local_138 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar17 < 1) {
          operator_delete((undefined8 *)(local_138 + -0x18));
        }
      }
      lVar9 = GetWorldRenderer();
      fVar23 = *(float *)(this + 0xc);
      fVar30 = (float)RandomRangeFloat(-6.0,6.0);
      fVar29 = *(float *)pPVar22;
      fVar31 = (float)RandomRangeFloat(-6.0,6.0);
      uVar26 = RandomRangeFloat(0.0,360.0);
      uVar25 = 0x40000000;
      ParticleSystem::Add((ParticleSystem *)(fVar23 + fVar30),fVar29 + fVar31,uVar26,0x40000000,0,
                          lVar9 + 200,0x56,0);
      lVar9 = GetWorldRenderer();
      fVar23 = *(float *)(this + 0xc);
      fVar31 = (float)RandomRangeFloat(-6.0,6.0);
      fVar30 = *(float *)pPVar22;
      pPVar39._0_4_ = (ParticleSystem *)(fVar23 + fVar31);
      fVar31 = (float)RandomRangeFloat(-6.0,6.0);
      fVar30 = fVar30 + fVar31;
      uVar28 = RandomRangeFloat(0.0,360.0);
      uVar26 = 0x56;
LAB_0095aa28:
      ParticleSystem::Add(pPVar39._0_4_,fVar30,uVar28,uVar25,0,lVar9 + 200,uVar26,0);
    }
    break;
  case 0x55:
    *(float *)(this + 0x24) = *(float *)(this + 0x24) - fVar30 * 0.5;
    fVar23 = fVar30 * 360.0 + *(float *)(this + 0x1c);
    if (360.0 <= fVar23) {
      fVar23 = fVar23 + -360.0;
    }
    *(int *)(this + 0x34) = 8 - (int)(fVar31 * 8.0);
    *(float *)(this + 0x1c) = fVar23;
    *(float *)(this + 0x20) = fVar30 * 0.5 + *(float *)(this + 0x20);
    break;
  case 0x56:
    *(float *)(this + 0x20) = fVar30 * 5.0 + *(float *)(this + 0x20);
    if (fVar31 < 0.2) {
      if ((*(float *)(this + 0x24) < 1.0) && (0 < *(int *)(this + 0x34))) {
        *(undefined4 *)(this + 0x24) = 0x40000000;
        fVar30 = (float)RandomRangeFloat(8.0,20.0);
        fVar23 = *(float *)(this + 0xc);
        fVar32 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
        fVar31 = cosf(fVar32);
        fVar29 = *(float *)(this + 0x10);
        pPVar39._0_4_ = (ParticleSystem *)(fVar23 + fVar30 * fVar31);
        fVar31 = sinf(fVar32);
        fVar29 = fVar29 + fVar30 * fVar31;
        fVar30 = (float)RandomRangeFloat(-20.0,20.0);
        *(float *)(this + 0x1c) = fVar30 + *(float *)(this + 0x1c);
        iVar17 = Random(4);
        if (iVar17 == 1) {
          pGVar13 = (GameLogicComponent *)GetGameLogic();
          local_190._0_4_ = pPVar39._0_4_;
          local_190._4_4_ = fVar29;
          FUN_010edbf8(&local_198,"audio/firework2.wav",auStack_1a0);
          GameLogicComponent::PlayPositioned(pGVar13,&local_190,&local_198);
          puVar14 = (undefined8 *)(local_198 + -0x18);
          if (puVar14 != &DAT_016128d0) {
            piVar19 = (int *)(local_198 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
LAB_0095b704:
            if (iVar17 < 1) {
              operator_delete(puVar14);
            }
          }
        }
        else if (iVar17 == 0) {
          pGVar13 = (GameLogicComponent *)GetGameLogic();
          local_178._0_4_ = pPVar39._0_4_;
          local_178._4_4_ = fVar29;
          FUN_010edbf8(&local_180,"audio/firework1.wav",auStack_188);
          GameLogicComponent::PlayPositioned(pGVar13,&local_178,&local_180);
          puVar14 = (undefined8 *)(local_180 + -0x18);
          if (puVar14 != &DAT_016128d0) {
            piVar19 = (int *)(local_180 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            goto LAB_0095b704;
          }
        }
        lVar9 = GetWorldRenderer();
        iVar17 = *(int *)(this + 0x34);
        uVar24 = *(undefined4 *)(this + 0x1c);
        uVar25 = 0x56;
        goto LAB_0095b384;
      }
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x57:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -2.5;
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x58:
    fVar23 = fVar30 + fVar30 + *(float *)(this + 0x24);
    fVar31 = *(float *)(this + 0x20) - fVar30;
    goto LAB_0095929c;
  case 0x59:
    *(float *)(this + 0x20) = fVar30 * 5.0 + *(float *)(this + 0x20);
    if (0.0 <= *(float *)(this + 0x24)) {
      if (0.2 <= fVar31) goto switchD_00956338_caseD_f;
    }
    else {
      *(undefined4 *)pPVar22 = 0;
    }
    *(undefined4 *)(this + 0x28) = 0;
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar25 = RandomRangeFloat(0.0,360.0);
    ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,0x41f00000,0,lVar9 + 200,0x57,0);
    break;
  case 0x5b:
    fVar29 = *(float *)(this + 0x24);
    fVar23 = -90.0;
    fVar31 = *(float *)(this + 0x1c) + fVar30 * fVar29;
    *(float *)(this + 0x1c) = fVar31;
    *(float *)(this + 0x20) = fVar30 / 3.0 + *(float *)(this + 0x20);
    if (-90.0 <= fVar31) {
      fVar23 = 90.0;
      if ((90.0 < fVar31) &&
         (*(undefined4 *)(this + 0x1c) = 0x42b40000, fVar31 = fVar23, 0.0 < fVar29))
      goto LAB_0095a558;
    }
    else {
      *(undefined4 *)(this + 0x1c) = 0xc2b40000;
      fVar31 = fVar23;
      if (fVar29 < 0.0) {
LAB_0095a558:
        fVar29 = 0.0;
        *(undefined4 *)(this + 0x24) = 0;
        fVar31 = fVar23;
      }
    }
    fVar23 = fVar30 * 160.0;
    if (0.0 <= fVar31) {
      fVar23 = -(fVar30 * 160.0);
    }
    *(float *)(this + 0x24) = fVar29 + fVar23;
    fVar31 = (float)RandomRangeFloat(fVar30 * -20.0,fVar30 * 20.0);
    *(float *)(this + 0x24) = fVar31 + *(float *)(this + 0x24);
    pPVar38 = this + 0x14;
    if ((*(float *)pPVar38 < -40.0) || (40.0 < *(float *)pPVar38)) {
      lVar9 = GetCamera();
      SetFloatWithTarget((float *)pPVar38,0.0,fVar30 * *(float *)(lVar9 + 0x30) * 0.5);
    }
    pPVar22 = this + 0x18;
    if (*(float *)pPVar22 < 0.0) {
      lVar9 = GetCamera();
      SetFloatWithTarget((float *)pPVar22,0.0,fVar30 * *(float *)(lVar9 + 0x30) * 0.5);
    }
    fVar31 = (float)RandomRangeFloat(fVar30 * -30.0,fVar30 * 30.0);
    *(float *)pPVar38 = fVar31 + *(float *)pPVar38;
    *(float *)pPVar22 = fVar30 * 5.0 + *(float *)pPVar22;
    break;
  case 0x5c:
  case 0xe3:
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar30 + fVar31;
    if (1.0 < fVar30 + fVar31) {
      *(undefined4 *)(this + 0x20) = 0x3f800000;
    }
switchD_00956338_caseD_49:
    fVar30 = fVar30 * 80.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x18) = fVar30;
    if (0.0 < fVar30) {
      *(undefined4 *)pPVar22 = 0;
      if (uVar16 == 0x49) {
        lVar9 = GetWorldRenderer();
        *(undefined4 *)(*(long *)(lVar9 + 0xb8) + 0x1c) = 0x3f800000;
        pGVar13 = (GameLogicComponent *)GetGameLogic();
        local_1d0 = *(undefined4 *)(this + 0xc);
        local_1cc = *(undefined4 *)(this + 0x10);
        FUN_010edbf8(&local_1d8,"audio/bigboom.wav",auStack_1e0);
        GameLogicComponent::PlayPositioned(pGVar13,&local_1d0,&local_1d8);
        if ((undefined8 *)(local_1d8 + -0x18) != &DAT_016128d0) {
          piVar19 = (int *)(local_1d8 + -8);
          do {
            iVar17 = *piVar19;
            cVar3 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
            if (bVar5) {
              *piVar19 = iVar17 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          if (iVar17 < 1) {
            operator_delete((undefined8 *)(local_1d8 + -0x18));
          }
        }
        lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
        ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,
                            0x3f800000,0,lVar9 + 200,1,0);
        iVar17 = 0x20;
        do {
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          uVar25 = RandomRangeFloat(0.0,360.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,0x41400000,0,lVar9 + 200,0x48,0);
          iVar8 = RandomRange(0,3);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          uVar25 = RandomRangeFloat(0.0,360.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,(float)iVar8,0,lVar9 + 200,0x29,0);
          iVar17 = iVar17 + -1;
        } while (iVar17 != 0);
        iVar17 = 0x10;
        do {
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          uVar25 = RandomRangeFloat(0.0,360.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,0x40c00000,0,lVar9 + 200,0x48,0);
          iVar17 = iVar17 + -1;
        } while (iVar17 != 0);
      }
      else {
        pGVar13 = (GameLogicComponent *)GetGameLogic();
        if (uVar16 == 0x5c) {
          local_1e4 = *(undefined4 *)(this + 0x10);
          local_1e8 = *(undefined4 *)(this + 0xc);
          FUN_010edbf8(&local_1f0,"audio/fire_pop.wav",auStack_1f8);
          GameLogicComponent::PlayPositioned(pGVar13,&local_1e8,&local_1f0);
          if ((undefined8 *)(local_1f0 + -0x18) != &DAT_016128d0) {
            piVar19 = (int *)(local_1f0 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar17 < 1) {
              operator_delete((undefined8 *)(local_1f0 + -0x18));
            }
          }
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,
                              0x3f800000,0,lVar9 + 200,1,0);
          lVar9 = GetApp();
          iVar17 = (int)(*(float *)(lVar9 + 0x1108) * 54.0);
          if (-10 < iVar17) {
            iVar8 = iVar17 + 10;
            iVar21 = 0;
            iVar1 = iVar8;
            if (iVar8 < 0) {
              iVar1 = iVar17 + 0xb;
            }
            do {
              lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
              pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
              uVar24 = *(undefined4 *)(this + 0x10);
              lVar15 = GetCamera();
              fVar30 = *(float *)(lVar15 + 0x30);
              fVar31 = (float)RandomRangeFloat(0.0,4.0);
              ParticleSystem::Add(pPVar39._0_4_,uVar24,
                                  (float)(iVar21 - (iVar1 >> 1)) * (fVar30 / ((float)iVar8 * 0.75)),
                                  fVar31 + 6.0,0,lVar9 + 200,0x5b,0);
              iVar21 = iVar21 + 1;
            } while (iVar21 < iVar8);
          }
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x5b,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x5b,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x5b,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          uVar25 = 0x5b;
        }
        else {
          local_1fc = *(undefined4 *)(this + 0x10);
          local_200 = *(undefined4 *)(this + 0xc);
          FUN_010edbf8(&local_208,"audio/fire_pop.wav",auStack_210);
          GameLogicComponent::PlayPositioned(pGVar13,&local_200,&local_208);
          if ((undefined8 *)(local_208 + -0x18) != &DAT_016128d0) {
            piVar19 = (int *)(local_208 + -8);
            do {
              iVar17 = *piVar19;
              cVar3 = '\x01';
              bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
              if (bVar5) {
                *piVar19 = iVar17 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar17 < 1) {
              operator_delete((undefined8 *)(local_208 + -0x18));
            }
          }
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,
                              0x3f800000,0,lVar9 + 200,1,0);
          lVar9 = GetApp();
          iVar17 = (int)(*(float *)(lVar9 + 0x1108) * 22.0);
          if (-10 < iVar17) {
            iVar8 = iVar17 + 10;
            iVar21 = 0;
            iVar1 = iVar8;
            if (iVar8 < 0) {
              iVar1 = iVar17 + 0xb;
            }
            do {
              lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
              pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
              uVar24 = *(undefined4 *)(this + 0x10);
              lVar15 = GetCamera();
              fVar30 = *(float *)(lVar15 + 0x30);
              fVar31 = (float)RandomRangeFloat(0.0,4.0);
              ParticleSystem::Add(pPVar39._0_4_,uVar24,
                                  (float)(iVar21 - (iVar1 >> 1)) * (fVar30 / ((float)iVar8 * 0.75)),
                                  fVar31 + 6.0,0,lVar9 + 200,0x87,0);
              iVar21 = iVar21 + 1;
            } while (iVar21 < iVar8);
          }
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x87,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x87,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          ParticleSystem::Add(pPVar39._0_4_,uVar24,0,fVar30 + 6.0,0,lVar9 + 200,0x87,0);
          lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
          pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
          uVar24 = *(undefined4 *)(this + 0x10);
          fVar30 = (float)RandomRangeFloat(0.0,4.0);
          uVar25 = 0x87;
        }
        uVar27 = (ulong)(uint)(fVar30 + 6.0);
        uVar26 = 0;
LAB_0095ac44:
        ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar26,uVar27,0,lVar9 + 200,uVar25,0);
      }
    }
    break;
  case 0x5d:
    fVar31 = *(float *)(this + 0x20);
    fVar23 = *(float *)(this + 0x24) + fVar30 * -1.5;
    *(float *)(this + 0x20) = fVar31 - fVar30;
    *(float *)(this + 0x24) = fVar23;
    if ((fVar23 < 0.0) || (fVar31 - fVar30 < 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x5f:
  case 0x98:
    if (fVar31 <= 0.5) {
      fVar31 = *(float *)(this + 0x20) + fVar30 * -2.0;
      *(float *)(this + 0x20) = fVar31;
      if (fVar31 < 0.0) {
        *(undefined4 *)pPVar22 = 0;
      }
      fVar31 = *(float *)(this + 0x24) - fVar30;
    }
    else {
      fVar23 = fVar30 * 1.5 + *(float *)(this + 0x24);
      fVar31 = fVar30 + *(float *)(this + 0x20);
      if (1.0 < fVar31) {
        fVar31 = 1.0;
      }
      bVar5 = false;
      bVar6 = true;
      bVar7 = false;
      if (uVar16 == 0x98) {
        bVar5 = false;
        bVar6 = false;
        bVar7 = true;
        if (!NAN(fVar23)) {
          bVar5 = fVar23 < 0.5;
          bVar6 = fVar23 == 0.5;
          bVar7 = false;
        }
      }
      *(float *)(this + 0x20) = fVar31;
      fVar31 = 0.5;
      if (bVar6 || bVar5 != bVar7) {
        fVar31 = fVar23;
      }
    }
    *(float *)(this + 0x24) = fVar31;
    if (uVar16 != 0x98) {
      pNVar10 = (NetObjectManager *)GetNetObjMgr();
      lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
      if (lVar9 != 0) {
        *(float *)(this + 0x14) =
             (*(float *)(lVar9 + 0x130) - *(float *)(lVar9 + 0x13c) * 0.5) * 0.4;
        *(float *)(this + 0x18) =
             (*(float *)(lVar9 + 0x140) - *(float *)(lVar9 + 0x14c) * 0.5) * 0.4;
      }
      if (*(int *)(this + 8) != 0x98) goto LAB_00956514;
    }
    fVar23 = *(float *)(this + 0x1c);
    fVar31 = fVar30 * 480.0;
    if (0.0 < *(float *)(this + 0x14)) goto LAB_00959928;
    *(float *)(this + 0x1c) = fVar23 - fVar31;
    break;
  case 0x60:
  case 0x87:
  case 0x10d:
  case 0x11e:
  case 0x11f:
    fVar23 = *(float *)(this + 0x24);
    *(float *)(this + 0x24) = fVar30 + fVar23;
    *(float *)(this + 0x18) = fVar30 * 120.0 + *(float *)(this + 0x18);
    if ((0.15 < fVar30 + fVar23) && (0.5 < fVar31)) {
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,0,0,
                          lVar9 + 200,0x14,0);
      *(float *)(this + 0x24) = *(float *)(this + 0x24) + -0.15;
    }
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar31 - fVar30;
    if (fVar31 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 99:
    if (*(int *)(this + 0x34) == 0) {
      SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 150.0);
      SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30 * 150.0);
      if (*(float *)(this + 0x28) < 1.0) {
        *(undefined4 *)(this + 0x34) = 1;
      }
      goto switchD_00956338_caseD_99;
    }
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    *(float *)(this + 0x24) = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -150.0;
    break;
  case 100:
    uVar24 = Random(2);
    fVar31 = *(float *)(this + 0x20);
    *(undefined4 *)(this + 0x34) = uVar24;
    *(float *)(this + 0x20) = fVar31 - fVar30;
    if (fVar31 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x65:
    fVar31 = *(float *)(this + 0x20);
    fVar23 = *(float *)(this + 0x24) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar31 - fVar30;
    *(float *)(this + 0x24) = fVar23;
    if ((fVar31 - fVar30 <= 0.0) || (fVar23 <= 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x68:
  case 0xec:
  case 0x101:
    fVar31 = *(float *)(this + 0x20);
    fVar23 = -2.0;
LAB_00956f44:
    fVar23 = fVar30 * fVar23;
LAB_00956f48:
    *(float *)(this + 0x20) = fVar31 + fVar23;
    break;
  case 0x69:
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar30 + fVar30 + *(float *)(this + 0x20);
    if (fVar31 <= 0.0) {
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
      uVar24 = *(undefined4 *)(this + 0x10);
      lVar9 = lVar9 + 200;
      uVar26 = 0x3f800000;
      uVar25 = 3;
LAB_0095a33c:
      ParticleSystem::Add(pPVar39._0_4_,uVar24,0,uVar26,0,lVar9,uVar25,0);
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x6a:
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -40.0;
    if (0.7 < fVar31) {
      *(undefined4 *)(this + 0x20) = 0x3f333333;
    }
    break;
  case 0x6c:
    if (*(int *)(this + 0x34) == 0) {
      fVar31 = fVar30 * 10.0 + *(float *)(this + 0x20);
      *(float *)(this + 0x20) = fVar31;
      if (2.0 <= fVar31) {
        *(undefined4 *)(this + 0x20) = 0x40000000;
        *(undefined4 *)(this + 0x34) = 1;
      }
    }
    else {
      fVar31 = *(float *)(this + 0x20);
      *(float *)(this + 0x20) = fVar31 - fVar30;
      if (fVar31 - fVar30 <= 0.0) {
        *(undefined4 *)pPVar22 = 0;
      }
    }
  case 0xb8:
    fVar31 = 720.0;
LAB_0095651c:
    *(float *)(this + 0x1c) = fVar30 * fVar31 + *(float *)(this + 0x1c);
    break;
  case 0x6f:
  case 0x12e:
    if (fVar31 <= 0.5) {
      fVar31 = *(float *)(this + 0x20) + fVar30 * -2.0;
      *(float *)(this + 0x20) = fVar31;
LAB_009577a4:
      if (fVar31 <= 0.0) {
        *(undefined4 *)pPVar22 = 0;
      }
    }
    else {
      fVar31 = *(float *)(this + 0x20);
      if (1.0 <= fVar31) goto LAB_009577a4;
      fVar31 = fVar30 + fVar30 + fVar31;
      *(float *)(this + 0x20) = fVar31;
      if (fVar31 < 1.0) goto LAB_009577a4;
      *(undefined4 *)(this + 0x20) = 0x3f800000;
    }
    fVar31 = (float)RandomRangeFloat(-10.0,10.0);
    *(float *)(this + 0x14) = *(float *)(this + 0x14) + fVar30 * fVar31;
    fVar31 = (float)RandomRangeFloat(-10.0,10.0);
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * fVar31;
    break;
  case 0x70:
  case 0x71:
  case 0xca:
    fVar30 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    *(float *)(this + 0x1c) = fVar30;
    if (0.01 < fVar31) {
      fVar31 = (float)RandomRangeFloat(0.01,fVar31 + fVar31);
      fVar30 = *(float *)(this + 0x1c);
    }
    *(float *)(this + 0x20) = fVar31;
    if (fVar30 < 0.0) {
      *(float *)(this + 0x1c) = fVar30 + 360.0;
    }
    break;
  case 0x72:
    fVar23 = *(float *)(this + 0x24) + fVar30 * -0.5;
    fVar31 = fVar30 + fVar30 + *(float *)(this + 0x20);
LAB_0095929c:
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar23;
    break;
  case 0x73:
  case 0x80:
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -5.0;
    if (fVar31 < 0.5) {
      *(float *)(this + 0x20) = fVar31;
      if (*(int *)(this + 0x34) == 0) {
        *(undefined4 *)(this + 0x34) = 1;
        fVar30 = (float)RandomRangeFloat(0.0,360.0);
        *(float *)(this + 0x1c) = fVar30;
        fVar31 = (fVar30 * 3.1415927) / 180.0;
        fVar30 = cosf(fVar31);
        *(float *)(this + 0x14) = fVar30 * 60.0;
        fVar30 = sinf(fVar31);
        *(float *)(this + 0x18) = fVar30 * 60.0;
      }
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x74:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 < 0.2) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x20);
    *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar30 * *(float *)(this + 0x18);
    *(float *)(this + 0x1c) = fVar23;
    *(float *)(this + 0x20) = fVar30 * 360.0 + *(float *)(this + 0x20);
    if (360.0 < fVar23) {
      do {
        fVar23 = fVar23 + -360.0;
      } while (360.0 < fVar23);
      *(float *)(this + 0x1c) = fVar23;
    }
    fVar29 = *(float *)(this + 0x14);
    fVar30 = cosf((fVar23 * 3.1415927) / 180.0);
    fVar30 = fVar30 * fVar31;
    fVar31 = 16.0;
LAB_00958340:
    *(float *)(this + 0xc) = fVar29 + fVar30 * fVar31;
    break;
  case 0x75:
  case 0x76:
    if (*(int *)(this + 0x38) == 1) {
      SetFloatWithTarget((float *)(this + 0x20),*(float *)(this + 0x24),fVar30 + fVar30);
      if (*(float *)pPVar22 <= 0.5) {
        fVar31 = -720.0;
        *(undefined4 *)(this + 0x24) = 0;
LAB_0095a42c:
        *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + fVar30 * fVar31;
        if (*(float *)(this + 0x20) <= 0.0) {
          *(undefined4 *)pPVar22 = 0;
        }
      }
      else {
        if (*(float *)(this + 0x24) <= *(float *)(this + 0x20)) goto LAB_0095a450;
        fVar31 = 720.0;
LAB_00957590:
        *(float *)(this + 0x1c) = fVar30 * fVar31 + *(float *)(this + 0x1c);
      }
    }
    else {
      SetFloatWithTarget((float *)(this + 0x20),*(float *)(this + 0x24),fVar30 * 0.5);
      if (*(float *)pPVar22 <= 2.0) {
        fVar31 = -360.0;
        *(undefined4 *)(this + 0x24) = 0;
        goto LAB_0095a42c;
      }
      if (*(float *)(this + 0x20) < *(float *)(this + 0x24)) {
        fVar31 = 360.0;
        goto LAB_00957590;
      }
LAB_0095a450:
      SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 200.0);
      SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30 * 200.0);
    }
    fVar30 = *(float *)(this + 0x1c);
    if (360.0 <= fVar30) {
      fVar30 = fVar30 + -360.0;
      *(float *)(this + 0x1c) = fVar30;
    }
    if (fVar30 < 0.0) {
      *(float *)(this + 0x1c) = fVar30 + 360.0;
    }
    break;
  case 0x78:
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    if (*(float *)(this + 0x24) <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x79:
  case 0x7b:
  case 0x10a:
    if (*(float *)(this + 0x14) <= 0.0) {
      fVar30 = *(float *)(this + 0x1c) - fVar30 * 1440.0;
      *(float *)(this + 0x1c) = fVar30;
      if (fVar30 < 0.0) {
        do {
          fVar30 = fVar30 + 360.0;
        } while (fVar30 < 0.0);
        goto LAB_0095a530;
      }
    }
    else {
      fVar30 = fVar30 * 1440.0 + *(float *)(this + 0x1c);
      *(float *)(this + 0x1c) = fVar30;
      if (360.0 <= fVar30) {
        do {
          fVar30 = fVar30 + -360.0;
        } while (360.0 <= fVar30);
LAB_0095a530:
        *(float *)(this + 0x1c) = fVar30;
      }
    }
    break;
  case 0x7a:
    fVar31 = fVar30 + fVar30 + *(float *)(this + 0x20);
    if (1.0 < fVar31) {
      fVar31 = 1.0;
    }
    *(float *)(this + 0x20) = fVar31;
    if (*(float *)(this + 0x14) <= 0.0) {
      fVar30 = *(float *)(this + 0x1c) - fVar30 * 1440.0;
      *(float *)(this + 0x1c) = fVar30;
      if (fVar30 < 0.0) {
        do {
          fVar30 = fVar30 + 360.0;
        } while (fVar30 < 0.0);
        goto LAB_0095a530;
      }
    }
    else {
      fVar30 = fVar30 * 1440.0 + *(float *)(this + 0x1c);
      *(float *)(this + 0x1c) = fVar30;
      if (360.0 <= fVar30) {
        do {
          fVar30 = fVar30 + -360.0;
        } while (360.0 <= fVar30);
        goto LAB_0095a530;
      }
    }
    break;
  case 0x7c:
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    *(float *)(this + 0x20) = fVar31 - fVar30;
    *(float *)(this + 0x18) = fVar30 * 120.0 + *(float *)(this + 0x18);
    if (fVar31 - fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x7e:
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
    if (lVar9 == 0) {
      *(undefined4 *)pPVar22 = 0;
    }
    else {
      fVar23 = *(float *)(lVar9 + 0x14) * 0.5 + *(float *)(lVar9 + 0xc);
      fVar31 = *(float *)(lVar9 + 0x10) * 0.5 + *(float *)(lVar9 + 8);
      *(float *)(this + 0xc) = fVar31;
      *(float *)(this + 0x10) = fVar23;
      *(float *)(this + 0xc) =
           fVar31 + *(float *)(lVar9 + 0x1664) *
                    (float)(int)((uint)*(byte *)(lVar9 + 0xd9) * -2 + 1);
      *(float *)(this + 0x10) = *(float *)(lVar9 + 0x1668) + fVar23;
    }
    *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
    break;
  case 0x7f:
    if (0.25 <= fVar31) {
      fVar30 = *(float *)(this + 0x20);
    }
    else {
      fVar30 = *(float *)(this + 0x20) + fVar30 * -4.0;
      *(float *)(this + 0x20) = fVar30;
    }
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x82:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.25;
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar29 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x20);
    fVar23 = 360.0;
    *(float *)(this + 0x18) = fVar30 * 200.0 + *(float *)(this + 0x18);
    fVar31 = fVar29 + -360.0;
    if (fVar29 <= 360.0) {
      fVar31 = fVar29;
    }
    *(float *)(this + 0x1c) = fVar31;
    if (fVar31 < 0.0) goto LAB_00959928;
    break;
  case 0x84:
  case 0x94:
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
    if (lVar9 == 0) {
      *(undefined4 *)pPVar22 = 0;
    }
    else {
      uVar16 = (uint)*(byte *)(lVar9 + 0xd9);
      fVar23 = *(float *)(lVar9 + 0x14) * 0.5 + *(float *)(lVar9 + 0xc) + 2.0;
      fVar31 = (*(float *)(lVar9 + 0x10) * 0.5 + *(float *)(lVar9 + 8) + 1.0) - (float)(uVar16 * 2);
      *(float *)(this + 0xc) = fVar31;
      *(float *)(this + 0x10) = fVar23;
      *(float *)(this + 0xc) = fVar31 + *(float *)(lVar9 + 0x1664) * (float)(int)(uVar16 * -2 + 1);
      fVar31 = *(float *)(lVar9 + 0x1668);
      *(uint *)(this + 0x34) = uVar16;
      *(float *)(this + 0x10) = fVar31 + fVar23;
    }
    fVar31 = *(float *)(this + 0x20);
    if (1.0 < fVar31) {
      fVar31 = fVar31 + fVar30 * -20.0;
      *(float *)(this + 0x20) = fVar31;
      *(float *)(this + 0x24) = fVar30 * 5.0 + *(float *)(this + 0x24);
    }
    if (1.0 <= fVar31) {
      fVar31 = *(float *)(this + 0x24);
      if (1.0 < fVar31) {
        *(undefined4 *)(this + 0x24) = 0x3f800000;
        fVar31 = 1.0;
      }
    }
    else {
      *(undefined8 *)(this + 0x20) = 0x3f8000003f800000;
      fVar31 = 1.0;
    }
    if (*(float *)pPVar22 < 1.0) {
      fVar31 = fVar31 - fVar30;
      *(float *)(this + 0x24) = fVar31;
    }
    if (fVar31 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x86:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -4.0;
    *(float *)(this + 0x20) = fVar30 * 16.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x89:
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 0x8d;
      this[0x3c] = (Particle)0x0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_310 = *(undefined4 *)(this + 0xc);
      local_30c = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_318,"audio/splat.wav",auStack_320);
      GameLogicComponent::PlayPositioned(pGVar13,&local_310,&local_318);
      if ((undefined8 *)(local_318 + -0x18) != &DAT_016128d0) {
        piVar19 = (int *)(local_318 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar17 < 1) {
          operator_delete((undefined8 *)(local_318 + -0x18));
        }
      }
      *(undefined4 *)(this + 0x28) = 0x3f000000;
      *(undefined8 *)(this + 0x20) = 0x3f8000003f000000;
      uVar24 = RandomRangeFloat(0.0,360.0);
      *(undefined4 *)(this + 0x1c) = uVar24;
      *(undefined8 *)(this + 0x14) = 0;
    }
    break;
  case 0x8a:
    fVar31 = *(float *)(this + 0x20) + fVar30 * -3.0;
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    *(float *)(this + 0x20) = fVar31;
    if (fVar31 < 0.0) {
      *(undefined4 *)(this + 8) = 0;
    }
    break;
  case 0x8d:
  case 0x9d:
  case 0x105:
  case 0x123:
  case 300:
  case 0x131:
    fVar23 = *(float *)(this + 0x20);
    fVar31 = *(float *)(this + 0x24) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar23 - fVar30;
    *(float *)(this + 0x24) = fVar31;
    if ((fVar23 - fVar30 <= 0.0) || (fVar31 <= 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x8f:
    *(float *)(this + 0x1c) = fVar30 * 720.0 + *(float *)(this + 0x1c);
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 0;
      fVar30 = (float)RandomRangeFloat(-80.0,80.0);
      fVar30 = fVar30 + 270.0;
      if (360.0 <= fVar30) {
        fVar30 = fVar30 + -360.0;
      }
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      uVar25 = 0x3f800000;
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),fVar30,
                          0x3f800000,0,lVar9 + 200,0x51,0);
      fVar30 = (float)RandomRangeFloat(-80.0,80.0);
      fVar30 = fVar30 + 270.0;
      if (360.0 <= fVar30) {
        fVar30 = fVar30 + -360.0;
      }
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),fVar30,
                          0x3f800000,0,lVar9 + 200,0x51,0);
      RandomRangeFloat(-80.0,80.0);
      uVar28 = RandomRangeFloat(0.0,360.0);
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
      fVar30 = *(float *)(this + 0x10);
      uVar26 = 0x51;
      goto LAB_0095aa28;
    }
    goto switchD_00956338_caseD_f;
  case 0x90:
  case 0x91:
  case 0x92:
  case 0x93:
  case 0xbe:
  case 200:
  case 0xd1:
  case 0xd9:
  case 0xf1:
  case 0xf4:
    if ((*(int *)(this + 0x34) == 1) ||
       (((0x33 < uVar16 - 0xbe || ((1L << ((ulong)(uVar16 - 0xbe) & 0x3f) & 0x8000000000401U) == 0))
        && (uVar16 != 0x90)))) {
      fVar23 = -(fVar30 * 720.0);
      if (0.0 <= *(float *)(this + 0x14)) {
        fVar23 = fVar30 * 720.0;
      }
      fVar23 = *(float *)(this + 0x1c) + fVar23;
      fVar29 = fVar23 + 360.0;
      if (0.0 <= fVar23) {
        fVar29 = fVar23;
      }
      *(float *)(this + 0x1c) = fVar29;
      if (360.0 <= fVar29) {
        *(float *)(this + 0x1c) = fVar29 + -360.0;
      }
    }
    if (*(int *)(this + 0x34) != 0) {
      fVar31 = *(float *)(this + 0x20);
      *(float *)(this + 0x20) = fVar31 - fVar30;
      *(float *)(this + 0x18) = fVar30 * 100.0 + *(float *)(this + 0x18);
      if (fVar31 - fVar30 <= 0.0) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
      break;
    }
    if (0.0 < fVar31) goto switchD_00956338_caseD_f;
    if (uVar16 == 0xd9) {
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
      uVar24 = *(undefined4 *)(this + 0x10);
      uVar26 = 0;
      lVar9 = lVar9 + 200;
      uVar25 = 0x6c;
      goto LAB_0095a33c;
    }
    if (uVar16 != 0xd1) {
      *(undefined4 *)(this + 0x34) = 1;
      *(undefined4 *)(this + 0x28) = 0x3f800000;
      fVar23 = *(float *)(this + 0x14);
      fVar31 = (float)RandomRangeFloat(5.0,150.0);
      fVar30 = -fVar31;
      if (fVar23 <= 0.0) {
        fVar30 = fVar31;
      }
      *(float *)(this + 0x14) = fVar30;
      uVar24 = RandomRangeFloat(-150.0,0.0);
      *(undefined4 *)(this + 0x18) = uVar24;
      break;
    }
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar25 = RandomRangeFloat(0.0,360.0);
    uVar26 = RandomRangeFloat(20.0,80.0);
    ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,uVar26,0,lVar9 + 200,0xd2,0);
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar25 = RandomRangeFloat(0.0,360.0);
    uVar26 = RandomRangeFloat(20.0,80.0);
    ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,uVar26,0,lVar9 + 200,0xd2,0);
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar25 = RandomRangeFloat(0.0,360.0);
    uVar26 = RandomRangeFloat(20.0,80.0);
    ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,uVar26,0,lVar9 + 200,0xd2,0);
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar25 = RandomRangeFloat(0.0,360.0);
    uVar26 = RandomRangeFloat(20.0,80.0);
    ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,uVar26,0,lVar9 + 200,0xd2,0);
    lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
    pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
    uVar24 = *(undefined4 *)(this + 0x10);
    uVar26 = RandomRangeFloat(0.0,360.0);
    uVar27 = RandomRangeFloat(20.0,80.0);
    uVar25 = 0xd2;
    goto LAB_0095ac44;
  case 0x99:
switchD_00956338_caseD_99:
    *(float *)(this + 0x24) = *(float *)(this + 0x24) - fVar30;
    break;
  case 0x9a:
  case 0xff:
    fVar31 = *(float *)(this + 0x24) - (fVar30 + fVar30);
    *(float *)(this + 0x20) = fVar30 + fVar30 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x9b:
  case 0x9c:
  case 0xbb:
  case 0xbc:
    if ((uVar16 | 0x20) == 0xbc) {
      *(undefined4 *)(this + 0x34) = 1;
    }
    if (fVar31 <= 0.0) {
      if (uVar16 - 0x9b < 2) {
        *(undefined4 *)(this + 8) = 0x9d;
        this[0x3c] = (Particle)0x0;
        pGVar13 = (GameLogicComponent *)GetGameLogic();
        local_2f8 = *(undefined4 *)(this + 0xc);
        local_2f4 = *(undefined4 *)(this + 0x10);
        FUN_010edbf8(&local_300,"audio/splat.wav",auStack_308);
        GameLogicComponent::PlayPositioned(pGVar13,&local_2f8,&local_300);
        puVar14 = (undefined8 *)(local_300 + -0x18);
        if (puVar14 != &DAT_016128d0) {
          piVar19 = (int *)(local_300 + -8);
          do {
            iVar17 = *piVar19;
            cVar3 = '\x01';
            bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
            if (bVar5) {
              *piVar19 = iVar17 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          goto LAB_0095b214;
        }
        goto LAB_0095b224;
      }
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0x9e:
  case 0xcb:
  case 0xda:
    iVar17 = *(int *)(this + 0x34);
    if ((uVar16 == 0xda) && (iVar17 != 0)) {
LAB_00956b60:
      if (iVar17 != 1) break;
    }
    else {
      fVar23 = -(fVar30 * 1280.0);
      if (0.0 <= *(float *)(this + 0x14)) {
        fVar23 = fVar30 * 1280.0;
      }
      fVar23 = *(float *)(this + 0x1c) + fVar23;
      fVar29 = fVar23 + 360.0;
      if (0.0 <= fVar23) {
        fVar29 = fVar23;
      }
      if (360.0 <= fVar29) {
        fVar29 = fVar29 + -360.0;
      }
      *(float *)(this + 0x1c) = fVar29;
      if (iVar17 != 0) goto LAB_00956b60;
      if (0.0 < fVar31) break;
      *(undefined4 *)(this + 0x34) = 1;
      *(float *)(this + 0x14) = *(float *)(this + 0x14) * 0.25;
      *(float *)(this + 0x18) = *(float *)(this + 0x18) * 0.25;
      if ((uVar16 == 0xda) || (uVar16 == 0xcb)) {
        *(undefined8 *)(this + 0x14) = 0;
      }
      *(undefined4 *)pPVar22 = 0x3f800000;
    }
    fVar30 = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x9f:
    fVar31 = -(fVar30 * 720.0);
    if (0.0 <= *(float *)(this + 0x14)) {
      fVar31 = fVar30 * 720.0;
    }
    fVar31 = *(float *)(this + 0x1c) + fVar31;
    fVar23 = fVar31 + 360.0;
    if (0.0 <= fVar31) {
      fVar23 = fVar31;
    }
    *(float *)(this + 0x1c) = fVar23;
    goto joined_r0x00958080;
  case 0xa3:
    *(float *)(this + 0x24) = fVar30 + fVar30 + *(float *)(this + 0x24);
    if (*(int *)(this + 0x34) != 1) {
      if ((*(int *)(this + 0x34) != 0) || (0.0 < fVar31)) break;
      *(undefined4 *)(this + 0x34) = 1;
      *(float *)(this + 0x14) = *(float *)(this + 0x14) * 0.25;
      *(float *)(this + 0x18) = *(float *)(this + 0x18) * 0.25;
      *(undefined4 *)(this + 0x28) = 0x3f800000;
    }
    fVar30 = *(float *)(this + 0x20) - (fVar30 + fVar30);
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xa4:
  case 0xa6:
    local_f0 = *(undefined4 *)(this + 0x20);
    local_ec = *(undefined4 *)(this + 0x24);
    local_f8._4_4_ = *(undefined4 *)(this + 0x10);
    local_f8._0_4_ = pPVar38._0_4_;
    for (fVar31 = (float)AngleBetweenPointsInDegrees(&local_f0,&local_f8); fVar31 < 0.0;
        fVar31 = fVar31 + 360.0) {
    }
    for (; 360.0 <= fVar31; fVar31 = fVar31 + -360.0) {
    }
    TurnAngleToward_Degrees((float *)(this + 0x1c),fVar31,fVar30 * 360.0 * 1.5);
    fVar30 = *(float *)(this + 0x28);
    if (fVar30 <= 0.0) {
      if (*(int *)(this + 8) == 0xa6) {
        lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
        ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),
                            *(undefined4 *)(this + 0x1c),0,0,lVar9 + 200,0x14,0);
      }
      else {
        *(undefined4 *)(this + 0x14) = 0;
        *(undefined4 *)(this + 0x18) = 0;
        *(undefined4 *)(this + 0x28) = 0x3ecccccd;
        *(undefined4 *)(this + 8) = 0xa5;
        *(int *)(this + 0xc) = (int)*(undefined8 *)(this + 0x20);
        *(int *)(this + 0x10) = (int)((ulong)*(undefined8 *)(this + 0x20) >> 0x20);
        *(undefined8 *)(this + 0x20) = 0x3dcccccd3dcccccd;
      }
    }
    else {
      local_100 = *(undefined4 *)(this + 0xc);
      local_fc = *(undefined4 *)(this + 0x10);
      local_108 = *(undefined4 *)(this + 0x20);
      local_104 = *(undefined4 *)(this + 0x24);
      fVar31 = (float)CL_Vec2<float>::distance((CL_Vec2<float> *)&local_100,(CL_Vec2 *)&local_108);
      fVar31 = (1.0 / fVar30) * fVar31;
      fVar23 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
      fVar30 = cosf(fVar23);
      *(float *)(this + 0x14) = fVar31 * fVar30;
      fVar30 = sinf(fVar23);
      *(float *)(this + 0x18) = fVar31 * fVar30;
    }
    break;
  case 0xa5:
    fVar23 = fVar30 + fVar30 + *(float *)(this + 0x20);
    if (0.5 < fVar23) {
      fVar23 = 0.5;
    }
    *(float *)(this + 0x20) = fVar23;
    fVar23 = fVar30 * 3.0;
    if (fVar31 <= 0.2) {
      fVar23 = fVar30 * -3.0;
    }
    fVar30 = *(float *)(this + 0x24) + fVar23;
    *(float *)(this + 0x24) = fVar30;
                        */
    if (fVar30 < 0.0) {
LAB_009597bc:
      *(undefined4 *)pPVar22 = 0;
    }
    goto joined_r0x009597c8;
  case 0xa9:
    fVar30 = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xab:
  case 0xac:
  case 0xad:
    if (fVar31 < 1.0) {
      *(float *)(this + 0x24) = *(float *)(this + 0x24) - fVar30;
    }
    fVar31 = 50.0;
    goto LAB_009590f0;
  case 0xaf:
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31 - fVar30;
    if (fVar31 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xb0:
    fVar31 = fVar30 * 720.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31;
    if (fVar31 < 360.0) break;
    fVar23 = -360.0;
    goto LAB_00956f48;
  case 0xb1:
  case 0xb2:
    if (fVar31 <= 0.75) {
      if (0.25 <= fVar31) goto LAB_00957608;
      fVar31 = *(float *)(this + 0x24) + fVar30 * -4.0;
      *(float *)(this + 0x24) = fVar31;
      if (fVar31 < 0.0) {
        *(undefined4 *)pPVar22 = 0;
      }
    }
    else {
      fVar31 = fVar30 * 4.0 + *(float *)(this + 0x24);
      *(float *)(this + 0x24) = fVar31;
      if (1.0 < fVar31) {
LAB_00957608:
        *(undefined4 *)(this + 0x24) = 0x3f800000;
      }
    }
    fVar31 = *(float *)(this + 0x20) - fVar30;
    *(float *)(this + 0x20) = fVar31;
    while (fVar31 <= 0.0) {
      *(int *)(this + 0x34) = 1 - *(int *)(this + 0x34);
      if (uVar16 == 0xb1) {
        fVar31 = fVar31 + 0.1;
      }
      else {
        fVar31 = (float)RandomRangeFloat(0.01,0.1);
        fVar31 = fVar31 + *(float *)(this + 0x20);
      }
      uVar16 = *(uint *)(this + 8);
      *(float *)(this + 0x20) = fVar31;
    }
    if (uVar16 == 0xb2) {
      SetFloatWithTarget((float *)(this + 0x1c),0.0,fVar30 * 30.0);
      *(float *)(this + 0x2c) = fVar30 + *(float *)(this + 0x2c);
    }
    break;
  case 0xb3:
    SetFloatWithTarget((float *)(this + 0x10),*(float *)(this + 0x30),fVar30 * 100.0);
    if (0.75 < *(float *)(this + 0x28)) {
LAB_00959838:
      fVar31 = *(float *)(this + 0x24);
      fVar30 = fVar30 * 4.0;
      goto LAB_00959848;
    }
    if ((*(float *)(this + 0x28) < 0.25) &&
       (fVar30 = *(float *)(this + 0x24) + fVar30 * -4.0, *(float *)(this + 0x24) = fVar30,
       fVar30 < 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xb4:
  case 0xe6:
    if (0.75 < fVar31) goto LAB_00959838;
    if (fVar31 < 0.25) {
      fVar30 = *(float *)(this + 0x24) + fVar30 * -4.0;
      *(float *)(this + 0x24) = fVar30;
      if (fVar30 < 0.0) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
      break;
    }
    goto LAB_00959858;
  case 0xb5:
    fVar23 = fVar30 + fVar30 + *(float *)(this + 0x24);
    if (1.0 <= *(float *)(this + 0x24)) {
      fVar23 = 1.0;
    }
    *(float *)(this + 0x24) = fVar23;
    if (0.25 <= fVar31) {
      fVar30 = *(float *)(this + 0x20);
    }
    else {
      fVar30 = *(float *)(this + 0x20) + fVar30 * -4.0;
      *(float *)(this + 0x20) = fVar30;
    }
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xb6:
    fVar30 = fVar30 + *(float *)(this + 0x24);
    *(float *)(this + 0x24) = fVar30;
    if (0.01 < fVar30) {
      do {
        *(float *)(this + 0x24) = fVar30 + -0.01;
        lVar9 = GetWorldRenderer();
        fVar23 = *(float *)(this + 0xc);
        fVar30 = (float)RandomRangeFloat(-10.0,10.0);
        fVar29 = *(float *)(this + 0x10);
        fVar31 = (float)RandomRangeFloat(-10.0,10.0);
        ParticleSystem::Add((ParticleSystem *)(fVar23 + fVar30),fVar29 + fVar31,
                            *(undefined4 *)(this + 0x1c),0,0,lVar9 + 200,0xb7,0);
        fVar30 = *(float *)(this + 0x24);
      } while (0.01 < fVar30);
      fVar31 = *(float *)pPVar22;
    }
    if (fVar31 <= 0.0) {
      iVar17 = 0x10;
      do {
        lVar9 = GetWorldRenderer();
        fVar23 = *(float *)(this + 0xc);
        fVar30 = (float)RandomRangeFloat(-10.0,10.0);
        fVar29 = *(float *)(this + 0x10);
        fVar31 = (float)RandomRangeFloat(-10.0,10.0);
        uVar25 = RandomRangeFloat(0.0,360.0);
        ParticleSystem::Add((ParticleSystem *)(fVar23 + fVar30),fVar29 + fVar31,uVar25,0x3f800000,0,
                            lVar9 + 200,0xb7,0);
        iVar17 = iVar17 + -1;
      } while (iVar17 != 0);
      break;
    }
    goto switchD_00956338_caseD_f;
  case 0xb7:
    fVar30 = *(float *)(this + 0x20) + fVar30 * -3.0;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xb9:
    fVar23 = fVar30 + *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar23;
    if (0.1 < fVar23) {
      iVar17 = *(int *)(this + 0x34);
      do {
        iVar17 = 1 - iVar17;
        fVar23 = fVar23 + -0.1;
      } while (0.1 < fVar23);
      *(int *)(this + 0x34) = iVar17;
      *(float *)(this + 0x20) = fVar23;
    }
    fVar23 = fVar30 * 4.0;
    if (fVar31 <= 0.25) {
      fVar23 = fVar30 * -4.0;
    }
    fVar30 = *(float *)(this + 0x24) + fVar23;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 <= 0.0) goto LAB_009597bc;
    goto joined_r0x009597c8;
  case 0xba:
    fVar29 = sinf(fVar31 * 3.14159 + fVar31 * 3.14159);
    fVar23 = fVar29;
    if (fVar29 <= 0.01) {
      fVar23 = 0.01;
    }
    *(float *)(this + 0x20) = fVar29 * 32.0 + fVar29 * 32.0;
    *(float *)(this + 0x24) = fVar23;
    if (fVar31 <= 0.0) {
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      ParticleSystem::Add(*(ParticleSystem **)(this + 0xc),*(undefined4 *)(this + 0x10),0,0x43dc0000
                          ,0,lVar9 + 200,0x61,0);
    }
switchD_00956338_caseD_40:
    if (*(float *)(this + 0x14) <= 0.0) {
      fVar30 = *(float *)(this + 0x1c) - fVar30 * 720.0;
LAB_009591b4:
      *(float *)(this + 0x1c) = fVar30;
LAB_009591b8:
      if (fVar30 < 0.0) {
        *(float *)(this + 0x1c) = fVar30 + 360.0;
      }
    }
    else {
      fVar23 = fVar30 * 720.0 + *(float *)(this + 0x1c);
LAB_00959190:
      *(float *)(this + 0x1c) = fVar23;
joined_r0x00958080:
      if (360.0 <= fVar23) {
LAB_0095919c:
        *(float *)(this + 0x1c) = fVar23 + -360.0;
      }
    }
    break;
  case 0xbd:
  case 0xd3:
    *(float *)(this + 0x1c) = fVar30 * 180.0 + *(float *)(this + 0x1c);
    uVar24 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar24;
    break;
  case 0xbf:
  case 0xd0:
    if (*(int *)(this + 0x34) != 2) {
      pWVar12 = (WorldTileMap *)GetTileMap();
      local_d0 = *(undefined4 *)(this + 0xc);
      local_cc = *(undefined4 *)(this + 0x10);
      this_00 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar12,&local_d0);
      if (this_00 != (Tile *)0x0) {
        lVar9 = GetGameLogic();
        uVar27 = Tile::IsCollidable(this_00,0,*(World **)(lVar9 + 0xe8),true);
        if ((uVar27 & 1) == 0) {
          pPVar38 = this + 0x1c;
          fVar34 = *(float *)pPVar38;
          fVar23 = 180.0;
          fVar32 = (fVar34 * 3.1415927) / 180.0;
          fVar31 = cosf(fVar32);
          fVar29 = *(float *)(this + 0x20);
          *(float *)(this + 0x14) = fVar31 * fVar29 * 0.25;
          fVar31 = sinf(fVar32);
          *(float *)(this + 0x18) = fVar31 * fVar29 * 0.25;
          fVar31 = fVar34 + fVar30 * *(float *)(this + 0x24);
          *(float *)pPVar38 = fVar31;
          if (fVar31 < 0.0) {
            do {
              fVar31 = fVar31 + 360.0;
            } while (fVar31 < 0.0);
            *(float *)pPVar38 = fVar31;
          }
          if (360.0 <= fVar31) {
            do {
              fVar31 = fVar31 + -360.0;
            } while (360.0 <= fVar31);
            *(float *)pPVar38 = fVar31;
          }
          if (*(int *)(this + 0x34) == 0) {
            fVar23 = 0.0;
          }
          TurnAngleToward_Degrees((float *)pPVar38,fVar23,fVar30 * 0.0);
          if (400.0 <= *(float *)(this + 0x20)) {
LAB_0095b10c:
            fVar31 = *(float *)pPVar38;
          }
          else {
            if (((fVar34 < 90.0) && (90.0 < *(float *)pPVar38)) && (*(float *)pPVar38 < 180.0)) {
LAB_0095b100:
              *(undefined4 *)(this + 0x1c) = 0x42b40000;
              *(undefined4 *)(this + 0x24) = 0;
              goto LAB_0095b10c;
            }
            if ((fVar34 <= 90.0) || (180.0 <= fVar34)) goto LAB_0095b10c;
            fVar31 = *(float *)pPVar38;
            if (fVar31 < 90.0) goto LAB_0095b100;
          }
          fVar23 = *(float *)(this + 0x20) + fVar30 * -15.0;
          bVar5 = true;
          if ((fVar31 <= 270.0) && (bVar5 = false, !NAN(fVar31))) {
            bVar5 = fVar31 < 90.0;
          }
          fVar29 = fVar30 * 50.0;
          if (!bVar5) {
            fVar29 = -(fVar30 * 50.0);
          }
          fVar29 = *(float *)(this + 0x24) + fVar29;
          *(float *)(this + 0x20) = fVar23;
          *(float *)(this + 0x24) = fVar29;
          fVar32 = cosf((fVar31 * 3.1415927) / 180.0);
          fVar32 = fVar30 * (1.0 - ABS(fVar32));
          if (180.0 <= fVar31) {
            fVar23 = fVar23 + fVar32 * -400.0;
            fVar32 = (fVar23 + -400.0) * 0.6;
            *(float *)(this + 0x20) = fVar23;
            if (fVar32 < 0.0) {
              if (270.0 <= fVar31) {
                if (fVar31 <= 270.0) goto LAB_0095b40c;
                fVar32 = fVar32 * -3.5;
              }
              else {
                fVar32 = fVar32 * 3.5;
              }
              fVar29 = fVar30 * fVar32 + fVar29;
              *(float *)(this + 0x24) = fVar29;
            }
LAB_0095b40c:
            fVar32 = (fVar23 + -600.0) * 0.6;
            if (0.0 < fVar32) {
              if (fVar31 < 270.0) {
                fVar29 = fVar30 * fVar32 + fVar29;
                goto LAB_0095b444;
              }
              if (270.0 < fVar31) {
                fVar30 = fVar30 * fVar32;
                goto LAB_0095b440;
              }
            }
          }
          else {
            fVar23 = fVar23 + fVar32 * 350.0;
            fVar32 = (fVar23 + -400.0) * 0.6;
            *(float *)(this + 0x20) = fVar23;
            if (fVar32 < 0.0) {
              fVar32 = fVar30 * fVar32;
              if (fVar31 <= 90.0) {
                fVar29 = fVar29 - fVar32;
              }
              else {
                fVar29 = fVar32 + fVar29;
              }
              *(float *)(this + 0x24) = fVar29;
            }
            fVar32 = (fVar23 + -600.0) * 0.6;
            if (0.0 < fVar32) {
              fVar30 = fVar30 * fVar32 * 3.5;
              if (fVar31 <= 90.0) {
LAB_0095b440:
                fVar29 = fVar29 - fVar30;
              }
              else {
                fVar29 = fVar30 + fVar29;
              }
LAB_0095b444:
              *(float *)(this + 0x24) = fVar29;
            }
          }
          if (0.0 <= fVar23) {
            if (700.0 < fVar23) {
              *(undefined4 *)(this + 0x20) = 0x442f0000;
            }
          }
          else {
            *(undefined4 *)(this + 0x20) = 0;
            if ((fVar31 == 270.0) && (fVar29 == 0.0)) {
              if (*(int *)(this + 0x34) == 0) {
                uVar24 = 0x42b20000;
                uVar20 = 0xc2b40000;
              }
              else {
                uVar24 = 0x42b60000;
                uVar20 = 0x42b40000;
              }
              *(undefined4 *)(this + 0x1c) = uVar24;
              *(undefined4 *)(this + 0x24) = uVar20;
              break;
            }
          }
          if (fVar29 <= 720.0) {
            if (fVar29 < -720.0) {
              *(undefined4 *)(this + 0x24) = 0xc4340000;
            }
          }
          else {
            *(undefined4 *)(this + 0x24) = 0x44340000;
          }
          break;
        }
      }
      *(undefined4 *)(this + 0x34) = 2;
      *(undefined4 *)(this + 0x20) = 0x3f800000;
      *(float *)(this + 0x14) = -*(float *)(this + 0x14) / 10.0;
      *(float *)(this + 0x18) = -*(float *)(this + 0x18) / 10.0;
      *(undefined4 *)(this + 0x28) = 0x40800000;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_d8 = *(undefined4 *)(this + 0xc);
      local_d4 = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_e0,"audio/wood_damage.wav",auStack_e8);
      GameLogicComponent::PlayPositioned(pGVar13,&local_d8,&local_e0);
      if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
        piVar19 = (int *)(local_e0 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar17 < 1) {
          operator_delete((undefined8 *)(local_e0 + -0x18));
        }
      }
      goto LAB_0095b260;
    }
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 200.0);
    SetFloatWithTarget((float *)(this + 0x18),0.0,fVar30 * 200.0);
    fVar30 = *(float *)(this + 0x20) + fVar30 * -0.25;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xc0:
    fVar30 = *(float *)(this + 0x24) + fVar30 * -2.0;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xc1:
  case 0xef:
switchD_00956338_caseD_c1:
    fVar31 = *(float *)(this + 0x24);
    fVar30 = fVar30 + fVar30;
LAB_00959848:
    fVar30 = fVar30 + fVar31;
    *(float *)(this + 0x24) = fVar30;
joined_r0x009597c8:
    if (1.0 < fVar30) {
LAB_00959858:
      *(undefined4 *)(this + 0x24) = 0x3f800000;
    }
    break;
  case 0xc2:
    pPVar18 = this + 0x20;
    fVar30 = fVar30 * 4.0 + *(float *)pPVar18;
    *(float *)pPVar18 = fVar30;
    local_a0[0] = 0x3f800000;
    pPVar38 = (Particle *)local_a0;
    if (fVar30 <= 1.0) {
      pPVar38 = pPVar18;
    }
    uVar24 = *(undefined4 *)pPVar38;
    fVar30 = fVar31 * 1.25 * 4.0 + 0.75;
    *(float *)(this + 0x24) = fVar30;
    *(undefined4 *)pPVar18 = uVar24;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    break;
  case 0xc4:
    fVar30 = fVar30 + *(float *)(this + 0x24);
    *(float *)(this + 0x24) = fVar30;
    while (0.02 <= fVar30) {
      *(float *)(this + 0x24) = fVar30 + -0.02;
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
      uVar24 = *(undefined4 *)(this + 0x10);
      uVar25 = RandomRangeFloat(*(float *)(this + 0x1c) + -10.0,*(float *)(this + 0x1c) + 10.0);
                        */
                        */
      ParticleSystem::Add(pPVar39._0_4_,uVar24,uVar25,*(undefined4 *)(this + 0x20),0,lVar9 + 200,
                          0x44,0);
      fVar30 = *(float *)(this + 0x24);
    }
    break;
  case 0xc5:
    if (fVar31 <= 0.5) {
      fVar31 = fVar31 + fVar31;
      *(float *)(this + 0x20) = fVar31;
    }
    else {
                        */
      fVar31 = fVar30 + *(float *)(this + 0x20);
      *(float *)(this + 0x20) = fVar31;
    }
    if (1.0 < fVar31) {
      *(undefined4 *)(this + 0x20) = 0x3f800000;
    }
    pPVar38 = this + 0x1c;
    fVar23 = *(float *)pPVar38;
    fVar29 = (fVar23 * 3.1415927) / 180.0;
    fVar31 = cosf(fVar29);
    *(float *)(this + 0x14) = fVar31 * 20.0;
    fVar31 = sinf(fVar29);
    *(float *)(this + 0x18) = fVar31 * 20.0;
    fVar23 = fVar23 + fVar30 * *(float *)(this + 0x24);
    *(float *)pPVar38 = fVar23;
    if (360.0 <= fVar23) {
      do {
        fVar23 = fVar23 + -360.0;
      } while (360.0 <= fVar23);
      *(float *)pPVar38 = fVar23;
    }
    if (fVar23 < 0.0) {
      do {
        fVar23 = fVar23 + 360.0;
      } while (fVar23 < 0.0);
      *(float *)pPVar38 = fVar23;
    }
    fVar23 = (float)RandomRangeFloat(fVar30 * -180.0,fVar30 * 180.0);
    fVar31 = fVar23 + *(float *)(this + 0x24);
    if (fVar23 + *(float *)(this + 0x24) <= -180.0) {
      fVar31 = -180.0;
    }
    if (180.0 < fVar31) {
      fVar31 = 180.0;
    }
    *(float *)(this + 0x24) = fVar31;
    if (32.0 < ABS(*(float *)(this + 0xc) - *(float *)(this + 0x2c)) +
               ABS(*(float *)(this + 0x10) - *(float *)(this + 0x30))) {
      local_c8 = *(float *)(this + 0xc);
      fStack_c4 = *(float *)(this + 0x10);
      local_c0 = *(float *)(this + 0x2c);
      fStack_bc = *(float *)(this + 0x30);
      fVar31 = (float)AngleBetweenPointsInDegrees(&local_c0,&local_c8);
      TurnAngleToward_Degrees((float *)pPVar38,fVar31,fVar30 * 1600.0);
    }
    *(int *)(this + 0x34) = 1 - *(int *)(this + 0x34);
    break;
  case 0xc6:
    fVar31 = *(float *)(this + 0x24) + fVar30 * -0.5;
    *(float *)(this + 0x20) = fVar30 * 10.0 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar31;
    if (fVar31 < 0.01) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 199:
    if (fVar31 <= 0.5) {
      fVar30 = -fVar30;
    }
    fVar30 = fVar30 + *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    if (1.0 < fVar30) {
      *(undefined4 *)(this + 0x20) = 0x3f800000;
    }
    break;
  case 0xc9:
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar30 + fVar31;
    if (0.1 <= fVar30 + fVar31) {
      fVar30 = (float)RandomRangeFloat(0.01,0.1);
      *(float *)(this + 0x20) = *(float *)(this + 0x20) - fVar30;
      lVar9 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
      pPVar39._0_4_ = *(ParticleSystem **)(this + 0xc);
      uVar24 = *(undefined4 *)(this + 0x10);
      lVar9 = lVar9 + 200;
      uVar26 = 0x3f800000;
      uVar25 = 2;
      goto LAB_0095a33c;
    }
    break;
  case 0xcd:
    if (*(int *)(this + 0x34) < 0) {
      *(float *)(this + 0xc) = (float)pPVar38._0_4_ - fVar30 * *(float *)(this + 0x14);
      *(float *)(this + 0x10) = *(float *)(this + 0x10) - fVar30 * *(float *)(this + 0x18);
      if (0.0 < fVar31) goto switchD_00956338_caseD_f;
      *(int *)(this + 0x34) = -*(int *)(this + 0x34);
      *(undefined4 *)(this + 0x28) = 0x3e800000;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_228 = *(undefined4 *)(this + 0xc);
      local_224 = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_230,"audio/slap.wav",auStack_238);
      GameLogicComponent::PlayPositioned(pGVar13,&local_228,&local_230);
      if ((undefined8 *)(local_230 + -0x18) != &DAT_016128d0) {
        piVar19 = (int *)(local_230 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar17 < 1) {
          operator_delete((undefined8 *)(local_230 + -0x18));
        }
      }
    }
    else {
      fVar30 = *(float *)(this + 0x20) + fVar30 * -0.8;
      *(float *)(this + 0x20) = fVar30;
      if (fVar30 < 0.0) {
        *(undefined4 *)(this + 0x20) = 0;
      }
    }
    break;
  case 0xce:
    fVar31 = *(float *)(this + 0x20) + fVar30 * -0.5;
    fVar23 = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x14) * 10.0;
    if (360.0 <= fVar23) {
      fVar23 = fVar23 + -360.0;
    }
    fVar29 = fVar23 + 360.0;
    if (0.0 <= fVar23) {
      fVar29 = fVar23;
    }
    *(float *)(this + 0x1c) = fVar29;
    *(float *)(this + 0x20) = fVar31;
joined_r0x009585ec:
    if (fVar31 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    fVar31 = 100.0;
LAB_009590f0:
    fVar23 = *(float *)(this + 0x18);
    fVar31 = fVar30 * fVar31;
LAB_009590f8:
    *(float *)(this + 0x18) = fVar31 + fVar23;
    break;
  case 0xcf:
    if (*(int *)(this + 0x34) == 0) {
      if (fVar31 <= 0.0) {
        *(undefined4 *)(this + 0x30) = *(undefined4 *)(this + 0x10);
        *(undefined4 *)(this + 0x34) = 1;
                    /* WARNING: Store size is inaccurate */
        *(undefined4 *)(this + 0x28) = 0x3e000000;
        *(Particle **)(this + 0x2c) = pPVar38._0_4_;
      }
    }
    else {
      pNVar10 = (NetObjectManager *)GetNetObjMgr();
      lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
      if (lVar9 == 0) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
      fVar30 = *(float *)(this + 0x28) * -8.0 + 1.0;
      fVar31 = *(float *)(lVar9 + 0x14);
      fVar23 = *(float *)(lVar9 + 0xc);
      if (fVar30 <= 0.0) {
        fVar30 = 0.0;
      }
      if (1.0 < fVar30) {
        fVar30 = 1.0;
      }
      *(float *)(this + 0xc) =
           (*(float *)(lVar9 + 0x10) * 0.5 + *(float *)(lVar9 + 8)) * fVar30 +
           *(float *)(this + 0x2c) * (1.0 - fVar30);
      *(float *)(this + 0x10) =
           (fVar31 * 0.5 + fVar23) * fVar30 + *(float *)(this + 0x30) * (1.0 - fVar30);
    }
    break;
  case 0xd2:
    *(float *)(this + 0x18) = fVar30 * 150.0 + *(float *)(this + 0x18);
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + fVar30 * *(float *)(this + 0x24);
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -2.0;
    break;
  case 0xd4:
  case 0x114:
    fVar30 = *(float *)(this + 0x20) + fVar30 * -2.0;
    *(float *)(this + 0x20) = fVar30;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xd5:
    goto switchD_00956338_caseD_d5;
  case 0xd8:
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -2.0;
    fVar30 = (float)RandomRangeFloat(fVar30 * -30.0,fVar30 * 30.0);
    *(float *)(this + 0x14) = fVar30 + *(float *)(this + 0x14);
    break;
  case 0xdb:
    *(float *)(this + 0x18) = fVar30 * 300.0 + *(float *)(this + 0x18);
    SetFloatWithTarget((float *)(this + 0x14),0.0,fVar30 * 30.0);
    local_b0 = *(undefined4 *)(this + 0x14);
    local_ac = *(undefined4 *)(this + 0x18);
    local_b8 = 0;
    uVar24 = AngleBetweenPointsInDegrees(&local_b0,&local_b8);
    *(undefined4 *)(this + 0x1c) = uVar24;
    break;
  case 0xde:
    fVar30 = 0.25 - fVar31;
    if (fVar31 <= 0.125) {
      fVar30 = fVar31;
    }
    fVar30 = fVar30 * 8.0 * *(float *)(this + 0x20);
    if (fVar30 <= 0.2) {
      fVar30 = 0.2;
    }
    *(float *)(this + 0x24) = fVar30;
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
    if (lVar9 == 0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    NetMoving::GetCollisionRectWorld();
    *(float *)(this + 0xc) = (local_280 + local_278) * 0.5;
    NetMoving::GetCollisionRectWorld();
    *(float *)(this + 0x10) = local_284 + -42.0;
    if (*(char *)(lVar9 + 0xd9) == '\0') {
      fVar30 = -2.0;
    }
    else {
      fVar30 = 2.0;
    }
    *(float *)(this + 0xc) = *(float *)(this + 0xc) + fVar30;
    break;
  case 0xdf:
    fVar29 = *(float *)(this + 0x20);
    fVar23 = fVar30 * 3.0;
    if (fVar31 <= 0.25) {
      fVar23 = fVar30 * -3.0;
    }
    fVar30 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    *(float *)(this + 0x1c) = fVar30;
    *(float *)(this + 0x20) = fVar29 + fVar23;
    if (fVar29 + fVar23 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    goto LAB_009591b8;
  case 0xe2:
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    lVar9 = NetObjectManager::GetObjectByNetID(pNVar10,*(int *)(this + 0x38));
    if (lVar9 == 0) {
      *(undefined4 *)pPVar22 = 0;
      fVar30 = 0.0;
    }
    else {
      bVar5 = (bool)((char)lVar9 + '\b');
      AvatarRenderData::GetHandSpot(bVar5,0.0);
      *(undefined4 *)(this + 0xc) = local_348;
      AvatarRenderData::GetHandSpot(bVar5,0.0);
      fVar30 = *(float *)(this + 0x28);
      *(undefined4 *)(this + 0x10) = local_34c;
    }
    fVar30 = *(float *)(this + 0x20) * (0.25 - fVar30) * 4.0;
    *(float *)(this + 0x24) = fVar30;
    if (fVar30 < 0.2) {
      *(undefined4 *)(this + 0x24) = 0x3e4ccccd;
    }
    break;
  case 0xe7:
  case 0x102:
  case 0x110:
  case 0x112:
    fVar31 = *(float *)(this + 0x20) - fVar30 / 0.75;
    if (fVar31 <= 0.0) {
      fVar31 = 0.0;
    }
    *(float *)(this + 0x20) = fVar31;
    *(float *)(this + 0x24) = fVar30 / 0.75 + *(float *)(this + 0x24);
    break;
  case 0xea:
    fVar31 = *(float *)(this + 0x20);
    *(float *)(this + 0x20) = fVar31 - fVar30;
    if (fVar31 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xeb:
    fVar31 = *(float *)(this + 0x24);
    *(float *)(this + 0x20) = fVar30 * 1.5 + *(float *)(this + 0x20);
    *(float *)(this + 0x24) = fVar31 - fVar30;
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + fVar30 * -50.0;
    if (fVar31 - fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    *(float *)(this + 0x1c) = fVar30 * 360.0 + *(float *)(this + 0x1c);
    pNVar10 = (NetObjectManager *)GetNetObjMgr();
    local_a8 = *(undefined4 *)(this + 0xc);
    local_a4 = *(undefined4 *)(this + 0x10);
    pNVar11 = (NetAvatar *)NetObjectManager::GetObjectByWorldPos(pNVar10,&local_a8);
    if (pNVar11 != (NetAvatar *)0x0) {
      NetAvatar::OnBadSmell(pNVar11);
    }
    break;
  case 0xee:
  case 0xfd:
    local_260 = -*(float *)(this + 0x14);
    fStack_25c = *(float *)(this + 0x18) + fVar30 * 100.0 * *(float *)(this + 0x24);
    *(float *)(this + 0x18) = fStack_25c;
    local_268 = 0;
    fVar31 = (float)AngleBetweenPointsInDegrees(&local_260,&local_268);
    fVar23 = *(float *)(this + 0x20);
    if (fVar31 <= 45.0) {
      fVar31 = 45.0;
    }
    if (135.0 < fVar31) {
      fVar31 = 135.0;
    }
    *(float *)(this + 0x1c) = fVar31;
    *(float *)(this + 0x20) = fVar23 - fVar30;
    if (fVar23 - fVar30 < 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0xf0:
    pPVar18 = this + 0x20;
    fVar30 = fVar30 * 4.0 + *(float *)pPVar18;
    *(float *)pPVar18 = fVar30;
    local_a0[0] = 0x3f800000;
    pPVar38 = (Particle *)local_a0;
    if (fVar30 <= 1.0) {
      pPVar38 = pPVar18;
    }
    uVar24 = *(undefined4 *)pPVar38;
    fVar30 = fVar31 * 5.85 * 4.0 + 0.75;
    *(float *)(this + 0x24) = fVar30;
    *(undefined4 *)pPVar18 = uVar24;
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
    }
    break;
  case 0xf5:
    if (1.5 <= fVar31) {
      fVar23 = *(float *)(this + 0x20);
      fVar31 = fVar30 * 0.15;
      goto LAB_00956f48;
    }
    fVar31 = *(float *)(this + 0x1c);
    bVar5 = true;
    if ((fVar31 <= 180.0) && (bVar5 = false, !NAN(fVar31))) {
      bVar5 = fVar31 < 0.0;
    }
    fVar31 = -0.1;
    if (!bVar5) {
      fVar31 = 0.1;
    }
    *(float *)(this + 0x20) = *(float *)(this + 0x20) + fVar30 * -0.15;
    fVar30 = (float)SinPulseByMS(300);
    *(float *)(this + 0x14) = fVar30 * *(float *)(this + 0x24) * 0.1;
    *(float *)(this + 0x18) = fVar31 * *(float *)(this + 0x24);
    break;
  case 0xf7:
    UpdateFlyingDisc(this,fVar30);
    break;
  case 0xfe:
    fVar30 = fVar31 + -0.5;
    if (fVar31 <= 0.5) {
      fVar30 = 0.5 - fVar31;
    }
    fVar30 = fVar30 + fVar30;
    fVar23 = fVar30 * 3.0;
    if (fVar31 <= 0.5) {
      fVar23 = fVar30;
    }
    *(float *)(this + 0x20) = fVar23;
    fVar23 = 1.0 - fVar30;
    if (fVar31 <= 0.5) {
      fVar23 = (1.0 - fVar30) * 0.8 + 0.2;
    }
    *(float *)(this + 0x24) = fVar23 * 255.0;
    break;
  case 0x100:
    fVar31 = *(float *)(this + 0x20);
    fVar23 = *(float *)(this + 0x24) + fVar30 * -1.5;
    *(float *)(this + 0x20) = fVar31 - fVar30;
    *(float *)(this + 0x24) = fVar23;
    if ((fVar23 < 0.0) || (fVar31 - fVar30 < 0.0)) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x104:
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 0x105;
      this[0x3c] = (Particle)0x0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_2b0 = *(undefined4 *)(this + 0xc);
      local_2ac = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_2b8,"audio/splat.wav",auStack_2c0);
      GameLogicComponent::PlayPositioned(pGVar13,&local_2b0,&local_2b8);
      puVar14 = (undefined8 *)(local_2b8 + -0x18);
      if (puVar14 != &DAT_016128d0) {
        piVar19 = (int *)(local_2b8 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
LAB_0095b214:
        if (iVar17 < 1) {
          operator_delete(puVar14);
        }
      }
LAB_0095b224:
      *(undefined4 *)(this + 0x28) = 0x3f000000;
      *(undefined8 *)(this + 0x20) = 0x3f8000003f800000;
      uVar24 = RandomRangeFloat(0.0,360.0);
      *(undefined4 *)(this + 0x1c) = uVar24;
      *(undefined8 *)(this + 0x14) = 0x41a0000000000000;
    }
    break;
  case 0x10b:
    if (fVar31 <= 0.1) {
      fVar30 = *(float *)(this + 0x20) + fVar30 * -2.0;
      *(float *)(this + 0x20) = fVar30;
    }
    else {
      fVar30 = *(float *)(this + 0x20);
    }
    if (fVar30 <= 0.0) {
      *(undefined4 *)pPVar22 = 0;
      goto LAB_0095b25c;
    }
    break;
  case 0x11a:
    fVar30 = *(float *)(this + 0x1c) + fVar30 * -720.0;
    goto LAB_009591b4;
  case 0x120:
    if (fVar31 < 0.1) {
      fVar31 = *(float *)(this + 0x24) + fVar30 / -5.0;
      fVar30 = *(float *)(this + 0x20) + fVar30 / -10.0;
      *(float *)(this + 0x20) = fVar30;
      *(float *)(this + 0x24) = fVar31;
      if ((fVar30 <= 0.0) || (fVar31 <= 0.0)) {
        *(undefined4 *)pPVar22 = 0;
        goto LAB_0095b25c;
      }
    }
    break;
  case 0x122:
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 0x123;
      this[0x3c] = (Particle)0x0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_2c8 = *(undefined4 *)(this + 0xc);
      local_2c4 = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_2d0,"audio/splat.wav",auStack_2d8);
      GameLogicComponent::PlayPositioned(pGVar13,&local_2c8,&local_2d0);
      puVar14 = (undefined8 *)(local_2d0 + -0x18);
      if (puVar14 != &DAT_016128d0) {
        piVar19 = (int *)(local_2d0 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        goto LAB_0095b214;
      }
      goto LAB_0095b224;
    }
    break;
  case 299:
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 300;
      this[0x3c] = (Particle)0x0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_2e0 = *(undefined4 *)(this + 0xc);
      local_2dc = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_2e8,"audio/splat.wav",auStack_2f0);
      GameLogicComponent::PlayPositioned(pGVar13,&local_2e0,&local_2e8);
      puVar14 = (undefined8 *)(local_2e8 + -0x18);
      if (puVar14 != &DAT_016128d0) {
        piVar19 = (int *)(local_2e8 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        goto LAB_0095b214;
      }
      goto LAB_0095b224;
    }
    break;
  case 0x130:
    if (fVar31 <= 0.0) {
      *(undefined4 *)(this + 8) = 0x131;
      this[0x3c] = (Particle)0x0;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_298 = *(undefined4 *)(this + 0xc);
      local_294 = *(undefined4 *)(this + 0x10);
      FUN_010edbf8(&local_2a0,"audio/splat.wav",auStack_2a8);
      GameLogicComponent::PlayPositioned(pGVar13,&local_298,&local_2a0);
      puVar14 = (undefined8 *)(local_2a0 + -0x18);
      if (puVar14 != &DAT_016128d0) {
        piVar19 = (int *)(local_2a0 + -8);
        do {
          iVar17 = *piVar19;
          cVar3 = '\x01';
          bVar5 = (bool)ExclusiveMonitorPass(piVar19,0x10);
          if (bVar5) {
            *piVar19 = iVar17 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        goto LAB_0095b214;
      }
      goto LAB_0095b224;
    }
  }
LAB_0095b250:
  fVar31 = *(float *)(this + 0x28);
switchD_00956338_caseD_f:
  if (fVar31 <= 0.0) {
LAB_0095b25c:
    *(undefined4 *)(this + 8) = 0;
  }
LAB_0095b260:
  if (lVar4 != local_98) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}