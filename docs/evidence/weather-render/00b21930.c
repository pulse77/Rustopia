/* Background_Party::Update() */

void __thiscall Background_Party::Update(Background_Party *this)

{
  uint uVar1;
  Background_Party BVar2;
  ulong uVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  BaseApp *this_00;
  ulong uVar9;
  ulong uVar10;
  ulong uVar11;
  uint uVar12;
  ulong uVar13;
  ulong uVar14;
  uint uVar15;
  ulong uVar16;
  ulong uVar17;
  ulong uVar18;
  ulong uVar19;
  ulong uVar20;
  long lVar21;
  long lVar22;
  float fVar23;
  undefined4 uVar24;
  float fVar25;
  float fVar26;

  this_00 = (BaseApp *)GetBaseApp();
  iVar4 = BaseApp::GetDeltaTick(this_00);
  fVar26 = (float)iVar4 / 1000.0;
  if (fVar26 == 0.0) {
    return;
  }
  fVar23 = *(float *)(this + 0xa0);
                    /* try { // try from 00b21978 to 00c219af has its CatchHandler @ 00b21978
                       catch() { ... } // from try @ 00b21978 with catch @ 00b21978
                       catch() { ... } // from try @ 00b21f64 with catch @ 00b21978 */
  *(float *)(this + 0xa0) = fVar23 - fVar26;
  if (fVar23 - fVar26 <= 0.0) {
    (**(code **)(*(long *)this + 0x18))(this,1);
  }
                    /* try { // try from 00b219b0 to 00c219c3 has its CatchHandler @ 00b2296c */
  *(float *)(this + 0xd0) = *(float *)(this + 0xd0) + fVar26 * 1000.0 * *(float *)(this + 0xc0);
  SetFloatWithTarget((float *)(this + 0xc0),*(float *)(this + 0xcc),fVar26 * 0.25);
                    /* try { // try from 00b219c8 to 00c219df has its CatchHandler @ 00b228e0 */
  SetFloatWithTarget((float *)(this + 0xb8),*(float *)(this + 0xc4),
                     fVar26 * (float)*(int *)(this + 0x100) * 0.125);
                    /* try { // try from 00b219f8 to 00c21a0b has its CatchHandler @ 00b22974 */
  SetFloatWithTarget((float *)(this + 0xbc),*(float *)(this + 200),
                     fVar26 * (float)*(int *)(this + 0x100) * 0.125);
                    /* try { // try from 00b21a0c to 00c21a23 has its CatchHandler @ 00b22920 */
  fVar23 = fVar26 / 10.0;
  SetFloatWithTarget((float *)(this + 0xe0),*(float *)(this + 0xec),fVar23);
  SetFloatWithTarget((float *)(this + 0xe4),*(float *)(this + 0xf0),fVar23);
                    /* try { // try from 00b21a38 to 00c21a4b has its CatchHandler @ 00b2297c */
  SetFloatWithTarget((float *)(this + 0xe8),*(float *)(this + 0xf4),fVar23);
                    /* try { // try from 00b21a4c to 00c21a5b has its CatchHandler @ 00b22984 */
                    /* try { // try from 00b21a70 to 00c21a83 has its CatchHandler @ 00b22ae4 */
                    /* try { // try from 00b21a84 to 00c21a8f has its CatchHandler @ 00b22aec */
  if (((ABS(*(float *)(this + 0xe0) - *(float *)(this + 0xec)) < 0.001) &&
      (ABS(*(float *)(this + 0xe4) - *(float *)(this + 0xf0)) < 0.001)) &&
     (ABS(*(float *)(this + 0xe8) - *(float *)(this + 0xf4)) < 0.001)) {
    uVar24 = RandomRangeFloat(0.0,1.0);
                    /* try { // try from 00b21aa0 to 00c21abb has its CatchHandler @ 00b22964 */
    *(undefined4 *)(this + 0xec) = uVar24;
    uVar24 = RandomRangeFloat(0.0,1.0);
    *(undefined4 *)(this + 0xf0) = uVar24;
                    /* try { // try from 00b21abc to 00c21acf has its CatchHandler @ 00b229bc */
    uVar24 = RandomRangeFloat(0.0,1.0);
    *(undefined4 *)(this + 0xf4) = uVar24;
  }
  uVar11 = *(ulong *)(this + 0xf8);
  uVar9 = uVar11 & 0xffffffff;
  uVar10 = uVar11 >> 0x20;
                    /* try { // try from 00b21ad0 to 00c21ae3 has its CatchHandler @ 00b228d8 */
  if (0 < (int)uVar11) {
    iVar4 = 0;
                    /* try { // try from 00b21ae4 to 00c21af3 has its CatchHandler @ 00b229c4 */
    uVar13 = uVar9;
    uVar14 = uVar10;
LAB_00b21af0:
                    /* try { // try from 00b21af4 to 00c21aff has its CatchHandler @ 00b229cc */
    if (0 < (int)uVar14) {
      iVar8 = 0;
      do {
        lVar21 = *(long *)(this + 0x120);
        uVar12 = iVar4 + (int)uVar13 * iVar8;
        uVar9 = -(ulong)(uVar12 >> 0x1f) & 0xfffffffc00000000 | (ulong)uVar12 << 2;
        fVar25 = *(float *)(lVar21 + uVar9);
        lVar22 = *(long *)(this + 0x108);
                    /* try { // try from 00b21b20 to 00c21b5f has its CatchHandler @ 00b228d8 */
        fVar23 = fVar25 - fVar26 * *(float *)(this + 0xb4);
        if (fVar25 <= fVar26 * *(float *)(this + 0xb4)) {
          fVar23 = 0.0;
        }
        *(float *)(lVar21 + uVar9) = fVar23;
        if (*(int *)(this + 0xa4) == 5) {
                    /* try { // try from 00b21b8c to 00c21b9f has its CatchHandler @ 00b22a14 */
          if (fVar23 <= 0.0) {
            iVar5 = *(int *)(this + 0xd8);
            goto LAB_00b21b94;
          }
        }
        else if ((*(int *)(this + 0xa4) == 0) && (fVar23 <= 0.0)) {
          iVar5 = RandomRange(0x40,0xff);
          iVar6 = RandomRange(0x40,0xff);
          iVar7 = RandomRange(0x40,0xff);
          iVar5 = iVar6 * 0x10000 + iVar5 * 0x100 + iVar7 * 0x1000000;
LAB_00b21b94:
                    /* try { // try from 00b21ba0 to 00c21bab has its CatchHandler @ 00b22a1c */
          *(int *)(lVar22 + (long)(int)uVar12 * 4) = iVar5;
          uVar24 = RandomRangeFloat(0.5,1.5);
          *(undefined4 *)(lVar21 + (long)(int)uVar12 * 4) = uVar24;
        }
        uVar10 = (ulong)*(uint *)(this + 0xfc);
                    /* try { // try from 00b21bb0 to 00c21bc3 has its CatchHandler @ 00b22a24 */
        iVar8 = iVar8 + 1;
        if ((int)*(uint *)(this + 0xfc) <= iVar8) goto code_r0x00b21bbc;
        uVar13 = (ulong)*(uint *)(this + 0xf8);
      } while( true );
    }
    goto LAB_00b21bc4;
  }
LAB_00b21bd8:
  fVar23 = *(float *)(this + 0xa8);
  *(float *)(this + 0xa8) = fVar23 - fVar26;
                    /* try { // try from 00b21be4 to 00c21c23 has its CatchHandler @ 00b228d8 */
  if (fVar23 - fVar26 <= 0.0) {
                    /* try { // try from 00b21c74 to 00c21c87 has its CatchHandler @ 00b22b5c */
    PickPattern(this);
    return;
  }
  iVar4 = *(int *)(this + 0xa4);
  iVar5 = (int)uVar10;
  iVar8 = (int)uVar9;
  switch(iVar4) {
  case 1:
  case 3:
    fVar26 = *(float *)(this + 0xac) - fVar26;
    *(float *)(this + 0xac) = fVar26;
    if (0.0 < fVar26) {
      return;
    }
                    /* try { // try from 00b21c24 to 00c21c37 has its CatchHandler @ 00b22a6c */
    iVar6 = -1;
    if (iVar4 == 1) {
      iVar6 = 1;
    }
                    /* try { // try from 00b21c38 to 00c21c47 has its CatchHandler @ 00b22a74 */
    iVar6 = iVar6 + *(int *)(this + 0xdc);
    *(float *)(this + 0xac) = fVar26 + *(float *)(this + 0xb0);
    *(int *)(this + 0xdc) = iVar6;
    if (iVar4 != 1) {
      if ((iVar4 == 3) && (iVar6 < 0)) {
LAB_00b21ea4:
        *(undefined4 *)(this + 0xa8) = 0;
        return;
                    /* try { // try from 00b21ea8 to 00c21eb3 has its CatchHandler @ 00b22b64 */
      }
    }
    else if (iVar8 <= iVar6) {
      *(undefined4 *)(this + 0xa8) = 0;
      return;
                    /* try { // try from 00b21c58 to 00c21c63 has its CatchHandler @ 00b228d8 */
    }
    if (0 < iVar5) {
      BVar2 = this[0xd4];
      lVar21 = *(long *)(this + 0x120);
      iVar4 = 0;
      do {
        if (BVar2 != (Background_Party)0x0) {
          *(int *)(*(long *)(this + 0x108) +
                  (long)((int)((ulong)*(undefined8 *)(this + 0xd8) >> 0x20) + (int)uVar9 * iVar4) *
                  4) = (int)*(undefined8 *)(this + 0xd8);
          iVar6 = *(int *)(this + 0xdc);
                    /* try { // try from 00b21e7c to 00c21e8b has its CatchHandler @ 00b22b24 */
          uVar9 = (ulong)*(uint *)(this + 0xf8);
          uVar10 = (ulong)*(uint *)(this + 0xfc);
        }
        iVar8 = (int)uVar9 * iVar4;
        iVar4 = iVar4 + 1;
        *(undefined4 *)(lVar21 + (long)(iVar6 + iVar8) * 4) = 0x3f800000;
      } while (iVar4 < (int)uVar10);
    }
    break;
  case 2:
  case 4:
    fVar26 = *(float *)(this + 0xac) - fVar26;
    *(float *)(this + 0xac) = fVar26;
                    /* try { // try from 00b21c8c to 00c21c9f has its CatchHandler @ 00b22aac */
    if (0.0 < fVar26) {
      return;
    }
    iVar6 = -1;
    if (iVar4 == 2) {
      iVar6 = 1;
    }
    iVar6 = iVar6 + *(int *)(this + 0xdc);
                    /* try { // try from 00b21cb0 to 00c21cc3 has its CatchHandler @ 00b22958 */
    *(float *)(this + 0xac) = fVar26 + *(float *)(this + 0xb0);
    *(int *)(this + 0xdc) = iVar6;
    if (iVar4 != 2) {
                    /* try { // try from 00b21e9c to 00c21ea7 has its CatchHandler @ 00b22958 */
      if ((iVar4 == 4) && (iVar6 < 0)) goto LAB_00b21ea4;
    }
    else if (iVar5 <= iVar6) {
      *(undefined4 *)(this + 0xa8) = 0;
      return;
                    /* try { // try from 00b21cc8 to 00c21cdb has its CatchHandler @ 00b22c44 */
    }
    if (0 < iVar8) {
      BVar2 = this[0xd4];
      lVar21 = *(long *)(this + 0x120);
      iVar4 = 0;
      do {
        if (BVar2 != (Background_Party)0x0) {
          *(int *)(*(long *)(this + 0x108) +
                  (long)(iVar4 + (int)uVar9 * (int)((ulong)*(undefined8 *)(this + 0xd8) >> 0x20)) *
                  4) = (int)*(undefined8 *)(this + 0xd8);
          iVar6 = *(int *)(this + 0xdc);
          uVar9 = (ulong)*(uint *)(this + 0xf8);
        }
        iVar8 = iVar4 + (int)uVar9 * iVar6;
        iVar4 = iVar4 + 1;
        *(undefined4 *)(lVar21 + (long)iVar8 * 4) = 0x3f800000;
      } while (iVar4 < (int)uVar9);
    }
    break;
  case 6:
  case 7:
    fVar26 = *(float *)(this + 0xac) - fVar26;
    *(float *)(this + 0xac) = fVar26;
                    /* try { // try from 00b21cdc to 00c21cef has its CatchHandler @ 00b22c4c */
    if (fVar26 <= 0.0) {
      iVar6 = -1;
      if (iVar4 == 6) {
        iVar6 = 1;
      }
      iVar6 = iVar6 + *(int *)(this + 0xdc);
      *(float *)(this + 0xac) = fVar26 + *(float *)(this + 0xb0);
                    /* try { // try from 00b21d00 to 00c21d13 has its CatchHandler @ 00b22c54 */
      *(int *)(this + 0xdc) = iVar6;
      if (iVar4 != 6) {
        if (iVar6 < 0) {
          *(undefined4 *)(this + 0xa8) = 0;
          return;
        }
      }
      else {
        iVar4 = iVar8 + 2;
        iVar7 = iVar5 + 2;
        if (-1 < iVar8 + 1) {
          iVar4 = iVar8 + 1;
        }
                    /* try { // try from 00b21d20 to 00c21d2b has its CatchHandler @ 00b22c5c */
        if (-1 < iVar5 + 1) {
          iVar7 = iVar5 + 1;
        }
        iVar8 = iVar7 >> 1;
        if (iVar4 >> 1 <= iVar7 >> 1) {
          iVar8 = iVar4 >> 1;
        }
        if (iVar8 <= iVar6) {
          *(undefined4 *)(this + 0xa8) = 0;
          return;
        }
      }
                    /* try { // try from 00b21eb4 to 00c21ec7 has its CatchHandler @ 00b22b6c */
      if (0 < iVar5) {
        uVar12 = 0;
        uVar13 = uVar9 & 0xffffffff;
        uVar17 = uVar9 & 0xffffffff;
                    /* try { // try from 00b21ec8 to 00c21edb has its CatchHandler @ 00b22b74 */
        uVar14 = uVar9 & 0xffffffff;
        do {
          uVar3 = uVar9;
          if (0 < (int)uVar14) {
                    /* try { // try from 00b21edc to 00c21eef has its CatchHandler @ 00b22b7c */
            uVar15 = 0;
            uVar16 = uVar13;
            uVar18 = uVar17;
            uVar19 = uVar10;
            uVar20 = uVar14;
            do {
              iVar4 = (int)uVar9;
              uVar1 = *(uint *)(this + 0xdc);
                    /* try { // try from 00b21ef0 to 00c21f03 has its CatchHandler @ 00b22b84 */
                    /* try { // try from 00b21f04 to 00c21f17 has its CatchHandler @ 00b22b8c */
                    /* try { // try from 00b21f18 to 00c21f2f has its CatchHandler @ 00b22b94 */
                    /* try { // try from 00b21f30 to 00c21f63 has its CatchHandler @ 00b22b9c */
              if ((((uVar15 == uVar1) || (uVar15 == ((int)uVar20 + -1) - uVar1)) &&
                  (((int)uVar1 <= (int)uVar12 && ((int)uVar12 <= (int)((int)uVar19 + ~uVar1))))) ||
                 ((((uVar12 == uVar1 || (uVar12 == (int)uVar19 + ~uVar1)) &&
                   ((int)uVar1 <= (int)uVar15)) && ((int)uVar15 <= (int)((int)uVar18 + ~uVar1))))) {
                if (this[0xd4] != (Background_Party)0x0) {
                  *(undefined4 *)
                   (*(long *)(this + 0x108) + (long)(int)(uVar15 + uVar12 * (int)uVar16) * 4) =
                       *(undefined4 *)(this + 0xd8);
                  iVar4 = *(int *)(this + 0xf8);
                  uVar10 = (ulong)*(uint *)(this + 0xfc);
                }
                    /* try { // try from 00b21f64 to 00c23333 has its CatchHandler @ 00b21978 */
                *(undefined4 *)(*(long *)(this + 0x120) + (long)(int)(uVar15 + uVar12 * iVar4) * 4)
                     = 0x3f800000;
                uVar11 = *(ulong *)(this + 0xf8);
              }
              uVar15 = uVar15 + 1;
              uVar19 = uVar11 >> 0x20;
              uVar9 = uVar11 & 0xffffffff;
              uVar16 = uVar11 & 0xffffffff;
              uVar18 = uVar11 & 0xffffffff;
              uVar20 = uVar11 & 0xffffffff;
              uVar13 = uVar11 & 0xffffffff;
              uVar17 = uVar11 & 0xffffffff;
              uVar14 = uVar11 & 0xffffffff;
              uVar3 = uVar11;
            } while ((int)uVar15 < (int)uVar11);
          }
          uVar9 = uVar3 & 0xffffffff;
          uVar12 = uVar12 + 1;
        } while ((int)uVar12 < (int)uVar10);
      }
    }
    break;
  case 9:
  case 10:
                    /* try { // try from 00b21d54 to 00c21d6f has its CatchHandler @ 00b22c64 */
    fVar26 = *(float *)(this + 0xac) - fVar26 * *(float *)(this + 0xb4);
    *(float *)(this + 0xac) = fVar26;
    if (fVar26 <= 0.0) {
      *(undefined4 *)(this + 0xac) = 0x3f800000;
      *(int *)(this + 0xa4) = 0x13 - iVar4;
                    /* try { // try from 00b21d80 to 00c21d93 has its CatchHandler @ 00b22c6c */
      iVar4 = RandomRange(0x40,0xff);
      iVar8 = RandomRange(0x40,0xff);
                    /* try { // try from 00b21da0 to 00c21db3 has its CatchHandler @ 00b22c74 */
      iVar5 = RandomRange(0x40,0xff);
      *(int *)(this + 0xd8) = iVar8 * 0x10000 + iVar4 * 0x100 + iVar5 * 0x1000000;
      if (0 < *(int *)(this + 0xfc)) {
        iVar8 = *(int *)(this + 0xf8);
        iVar5 = *(int *)(this + 0xfc);
                    /* try { // try from 00b21dc4 to 00c21dcf has its CatchHandler @ 00b22c7c */
        iVar4 = 0;
        do {
          if (0 < iVar8) {
            iVar6 = 0;
            do {
                    /* try { // try from 00b21ddc to 00c21def has its CatchHandler @ 00b22c84 */
              if ((iVar4 + iVar6) % 2 == *(int *)(this + 0xa4) + -9) {
                if (this[0xd4] != (Background_Party)0x0) {
                  *(undefined4 *)(*(long *)(this + 0x108) + (long)(iVar6 + iVar4 * iVar8) * 4) =
                       *(undefined4 *)(this + 0xd8);
                  iVar8 = *(int *)(this + 0xf8);
                  iVar5 = *(int *)(this + 0xfc);
                }
                *(undefined4 *)(*(long *)(this + 0x120) + (long)(iVar6 + iVar4 * iVar8) * 4) =
                     0x3f800000;
              }
              iVar6 = iVar6 + 1;
            } while (iVar6 < iVar8);
          }
          iVar4 = iVar4 + 1;
        } while (iVar4 < iVar5);
      }
    }
  }
  return;
code_r0x00b21bbc:
  uVar9 = *(ulong *)(this + 0xf8);
  uVar11 = uVar9;
LAB_00b21bc4:
  iVar4 = iVar4 + 1;
  uVar14 = uVar11 >> 0x20;
  uVar13 = uVar11 & 0xffffffff;
  if ((int)uVar11 <= iVar4) goto LAB_00b21bd8;
  goto LAB_00b21af0;
}
