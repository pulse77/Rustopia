
undefined8 FUN_1402d0260(void)

{
  undefined1 auVar1 [16];
  undefined1 auVar2 [16];
  undefined1 auVar3 [16];
  undefined1 auVar4 [16];
  undefined1 auVar5 [16];
  undefined1 auVar6 [16];
  undefined1 auVar7 [16];
  ulonglong uVar8;
  sbyte sVar9;
  byte bVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  longlong lVar13;
  longlong lVar14;
  ulonglong uVar15;
  double dVar16;
  longlong lVar17;
  ulonglong uVar18;
  uint uVar19;
  ulonglong uVar20;
  bool bVar21;
  float fVar22;
  undefined8 uVar25;
  undefined1 auVar26 [16];
  undefined1 auVar27 [16];
  double dVar23;
  undefined1 in_ZMM0 [64];
  undefined1 auVar28 [64];
  double dVar24;
  undefined1 auVar29 [64];
  undefined1 auVar30 [64];
  undefined1 extraout_var [56];
  undefined1 auVar31 [64];
  undefined1 auVar32 [64];
  undefined1 auVar33 [64];
  double dVar34;
  undefined1 auVar35 [16];
  uint local_38 [2];
  undefined1 local_30 [48];
  
  fVar22 = in_ZMM0._0_4_;
  if (DAT_14050d3b8 != 0) {
    if (((uint)fVar22 & 0x7f800000) == 0x7f800000) {
      uVar25 = FUN_1402e1e44();
      return uVar25;
    }
    dVar16 = (double)fVar22;
    dVar23 = ABS(dVar16);
    if ((longlong)dVar23 < 0x3fe921fb54442d19) {
      if ((longlong)dVar23 < 0x3f80000000000000) {
        if ((longlong)dVar23 < 0x3f20000000000000) {
          return in_ZMM0._0_8_;
        }
        auVar26._0_8_ = -(dVar16 * dVar16 * dVar16 * 0.16666666666666666) + dVar16;
        auVar26._8_8_ = 0;
      }
      else {
        dVar23 = dVar16 * dVar16;
        auVar26._8_8_ = in_ZMM0._8_8_;
        auVar26._0_8_ =
             (dVar23 * (dVar23 * (dVar23 * 2.7557319223985893e-06 + -0.0001984126984126984) +
                       0.008333333333333333) + -0.16666666666666666) * dVar16 * dVar23 + dVar16;
      }
    }
    else {
      if ((longlong)dVar23 < 0x4170008ac0000000) {
        auVar6 = vpmovsxdq_avx(ZEXT416((uint)(int)(ABS(dVar23) * 0.6366197723675814 + 0.5)));
        auVar35._0_8_ = auVar6._0_8_ & 3;
        auVar35._8_8_ = auVar6._8_8_ & 3;
        auVar6 = vshufps_avx(auVar6,auVar6,8);
        auVar6 = vcvtdq2pd_avx(auVar6);
        dVar23 = (-(auVar6._0_8_ * 1.5707963267341256) + dVar23) -
                 auVar6._0_8_ * 6.077100506506192e-11;
      }
      else {
        uVar20 = ((ulonglong)dVar23 >> 0x34) - 0x3ff;
        lVar17 = -((uVar20 >> 3) - 0x86);
        uVar12 = (ulonglong)dVar23 & 0xfffffffffffff | 0x10000000000000;
        auVar6._8_8_ = 0;
        auVar6._0_8_ = *(ulonglong *)(&DAT_14037a290 + lVar17);
        auVar3._8_8_ = 0;
        auVar3._0_8_ = uVar12;
        auVar7._8_8_ = 0;
        auVar7._0_8_ = SUB168(auVar6 * auVar3,8);
        uVar11 = SUB168(auVar6 * auVar3,0);
        auVar1._8_8_ = 0;
        auVar1._0_8_ = *(ulonglong *)(&DAT_14037a298 + lVar17);
        auVar4._8_8_ = 0;
        auVar4._0_8_ = uVar12;
        uVar20 = uVar20 & 7;
        auVar7 = auVar1 * auVar4 + auVar7;
        uVar8 = auVar7._0_8_;
        auVar2._8_8_ = 0;
        auVar2._0_8_ = *(ulonglong *)(&UNK_14037a2a0 + lVar17);
        auVar5._8_8_ = 0;
        auVar5._0_8_ = uVar12;
        uVar18 = auVar7._8_8_ + SUB168(auVar2 * auVar5,0);
        uVar15 = 0;
        bVar10 = (byte)(0x36 - uVar20) & 0x3f;
        uVar12 = uVar18 >> bVar10;
        bVar21 = (bool)(((0x36 - uVar20 & 0x3f) != 0) * ((uVar18 >> bVar10 - 1 & 1) != 0));
        if (bVar21) {
          uVar18 = ~uVar18;
          uVar8 = ~uVar8;
          uVar11 = ~uVar11;
          uVar15 = 0x8000000000000000;
        }
        auVar35 = ZEXT416((int)uVar12 + (uint)bVar21 & 3);
        sVar9 = (char)uVar20 + 10;
        uVar12 = (uVar18 << sVar9) >> sVar9;
        lVar13 = uVar20 - 0x36;
        lVar17 = 0x3f;
        if (uVar12 != 0) {
          for (; uVar12 >> lVar17 == 0; lVar17 = lVar17 + -1) {
          }
        }
        uVar18 = uVar8;
        if (uVar12 == 0) {
          lVar17 = 0x3f;
          if (uVar8 != 0) {
            for (; uVar8 >> lVar17 == 0; lVar17 = lVar17 + -1) {
            }
          }
          lVar13 = uVar20 - 0x76;
          uVar18 = uVar11;
          uVar12 = uVar8;
        }
        lVar14 = lVar17 + -0x34;
        if (lVar14 < 0) {
          bVar10 = -(byte)lVar14;
          uVar12 = uVar12 << (bVar10 & 0x3f) | uVar18 >> (-(bVar10 - 0x40) & 0x3f);
        }
        else if (lVar14 != 0) {
          uVar12 = uVar12 >> ((byte)lVar14 & 0x3f);
        }
        dVar23 = (double)(uVar12 & 0xffefffffffffffff | uVar15 | lVar13 + lVar17 + 0x3ff << 0x34) *
                 1.5707963267948966;
      }
      uVar11 = auVar35._0_8_;
      if ((uVar11 & 1) == 1) {
        uVar8 = 0x3ff0000000000000;
        dVar23 = dVar23 * dVar23;
        dVar23 = (dVar23 * (dVar23 * (dVar23 * -2.755731922398589e-07 + 2.4801587301587298e-05) +
                           -0.0013888888888888887) + 0.041666666666666664) * dVar23 * dVar23 +
                 dVar23 * -0.5 + 1.0;
      }
      else {
        dVar24 = dVar23 * dVar23;
        dVar23 = (dVar24 * (dVar24 * (dVar24 * 2.7557319223985893e-06 + -0.0001984126984126984) +
                           0.008333333333333333) + -0.16666666666666666) * dVar23 * dVar24 + dVar23;
        uVar8 = 0;
      }
      auVar26._0_8_ =
           (double)(~(ulonglong)dVar16 & 0x8000000000000000 ^
                   (ulonglong)dVar23 ^
                   ~-(ulonglong)(uVar11 == 2 || uVar11 == 3) & 0x8000000000000000);
      auVar26._8_8_ =
           ~in_ZMM0._8_8_ & 0x8000000000000000 ^
           uVar8 ^ ~-(ulonglong)(auVar35._8_8_ == 2 || auVar35._8_8_ == 3) & 0x8000000000000000;
    }
    auVar27._0_4_ = (float)auVar26._0_8_;
    auVar27._4_12_ = auVar26._4_12_;
    return auVar27._0_8_;
  }
  if (((uint)fVar22 & 0x7f800000) == 0x7f800000) {
    uVar25 = FUN_1402e1e44();
    return uVar25;
  }
  auVar28._8_56_ = in_ZMM0._8_56_;
  dVar23 = (double)fVar22;
  dVar16 = ABS(dVar23);
  if ((longlong)dVar16 < 0x3fe921fb54442d19) {
    if ((longlong)dVar16 < 0x3f80000000000000) {
      if ((longlong)dVar16 < 0x3f20000000000000) {
        return in_ZMM0._0_8_;
      }
      auVar28._0_8_ = dVar23 - dVar23 * dVar23 * dVar23 * 0.16666666666666666;
    }
    else {
      dVar16 = dVar23 * dVar23;
      auVar28._0_8_ =
           dVar23 + ((dVar16 * 2.7557319223985893e-06 + -0.0001984126984126984) * dVar16 * dVar16 +
                    dVar16 * 0.008333333333333333 + -0.16666666666666666) * dVar23 * dVar16;
    }
    goto LAB_1402d05e6;
  }
  bVar21 = dVar23 != dVar16;
  if (bVar21) {
    dVar23 = 0.0 - dVar23;
  }
  if ((ulonglong)dVar16 < 0x416e848000000000) {
    local_38[0] = (uint)(dVar23 * 0.6366197723675814 + 0.5);
    auVar29._16_48_ = in_ZMM0._16_48_;
    auVar29._0_16_ = ZEXT416(local_38[0]);
    dVar34 = (double)(int)local_38[0];
    dVar23 = dVar23 - dVar34 * 1.5707963267341256;
    auVar28._8_56_ = auVar29._8_56_;
    dVar24 = dVar23 - dVar34 * 6.077100506506192e-11;
    uVar11 = (ulonglong)ABS(dVar24) >> 0x34;
    if (0xf < (longlong)(((ulonglong)dVar16 >> 0x34) - uVar11)) {
      dVar24 = dVar23 - dVar34 * 6.077100506303966e-11;
      dVar24 = dVar24 - (dVar34 * 2.0222662487959506e-21 -
                        ((dVar23 - dVar24) - dVar34 * 6.077100506303966e-11));
    }
    auVar28._0_8_ = dVar24;
    if (0x3f1 < uVar11) goto LAB_1402d050e;
    if (uVar11 < 0x3df) {
      if ((local_38[0] & 1) != 0) {
        auVar28._0_16_ = ZEXT816(0x3ff0000000000000);
        auVar28._16_48_ = auVar29._16_48_;
      }
    }
    else if ((local_38[0] & 1) == 0) {
      auVar28._0_8_ = dVar24 - dVar24 * 0.16666666666666666 * dVar24 * dVar24;
    }
    else {
      auVar30._0_16_ = ZEXT816(0x3ff0000000000000);
      auVar30._16_48_ = auVar29._16_48_;
      auVar28._8_56_ = auVar30._8_56_;
      auVar28._0_8_ = 1.0 - dVar24 * dVar24 * 0.5;
    }
  }
  else {
    auVar28._0_8_ = (double)__remainder_piby2d2f_forC(dVar23,local_30,local_38);
    auVar28._8_56_ = extraout_var;
LAB_1402d050e:
    dVar23 = auVar28._0_8_;
    dVar16 = dVar23 * dVar23;
    if ((local_38[0] & 1) == 0) {
      auVar28._0_8_ =
           dVar23 + ((dVar16 * 2.7557319223985893e-06 + -0.0001984126984126984) * dVar16 * dVar16 +
                    dVar16 * 0.008333333333333333 + -0.16666666666666666) * dVar23 * dVar16;
    }
    else {
      auVar31._16_48_ = auVar28._16_48_;
      auVar31._0_16_ = ZEXT816(0xbfe0000000000000);
      auVar28._8_56_ = auVar31._8_56_;
      auVar28._0_8_ =
           dVar16 * -0.5 + 1.0 +
           ((dVar16 * -2.755731922398589e-07 + 2.4801587301587298e-05) * dVar16 * dVar16 +
           dVar16 * -0.0013888888888888887 + 0.041666666666666664) * dVar16 * dVar16;
    }
  }
  uVar19 = (uint)bVar21;
  if ((local_38[0] >> 1 & uVar19) == 0 && (~(local_38[0] >> 1) & ~uVar19 & 1) == 0) {
    dVar23 = auVar28._0_8_;
    auVar32._16_48_ = auVar28._16_48_;
    auVar32._0_16_ = ZEXT816(0);
    auVar28._8_56_ = auVar32._8_56_;
    auVar28._0_8_ = 0.0 - dVar23;
  }
LAB_1402d05e6:
  auVar33._4_60_ = auVar28._4_60_;
  auVar33._0_4_ = (float)auVar28._0_8_;
  return auVar33._0_8_;
}


