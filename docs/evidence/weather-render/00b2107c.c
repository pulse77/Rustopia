
/* Background_Party::PickPattern() */

void __thiscall Background_Party::PickPattern(Background_Party *this)

{
  uint uVar1;
  Background_Party BVar2;
  undefined4 uVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  uint uVar7;
  long lVar8;
  ulong uVar9;
  ulong uVar10;
  int iVar11;
  uint uVar12;
  ulong uVar13;
  ulong uVar14;
  ulong uVar15;
  ulong uVar16;
  ulong uVar17;
  ulong uVar18;
  ulong uVar19;
  ulong uVar20;
  ulong uVar21;
  
  uVar3 = RandomRange(0,8);
  *(undefined4 *)(this + 0xa4) = uVar3;
  iVar4 = Random(10);
  if (iVar4 == 0) {
    *(undefined4 *)(this + 0xa4) = 0;
  }
  uVar3 = RandomRangeFloat(0.0,(float)*(int *)(this + 0x100) * 0.25);
  *(undefined4 *)(this + 0xc4) = uVar3;
  uVar3 = RandomRangeFloat(0.1,1.0);
  *(undefined4 *)(this + 0xcc) = uVar3;
  uVar3 = RandomRangeFloat(0.0,(float)*(int *)(this + 0x100) * 0.25);
  *(undefined4 *)(this + 200) = uVar3;
  iVar4 = Random(8);
  if (iVar4 == 0) {
    *(undefined8 *)(this + 0xc4) = 0;
  }
  iVar4 = Random(2);
  this[0xd4] = (Background_Party)(iVar4 != 0);
  switch(*(undefined4 *)(this + 0xa4)) {
  case 1:
  case 3:
    *(undefined4 *)(this + 0xa8) = 0x42c80000;
    iVar4 = RandomRange(0x40,0xff);
    iVar5 = RandomRange(0x40,0xff);
    iVar6 = RandomRange(0x40,0xff);
    *(int *)(this + 0xd8) = iVar5 * 0x10000 + iVar4 * 0x100 + iVar6 * 0x1000000;
    uVar3 = RandomRangeFloat(0.3,1.0);
    *(undefined4 *)(this + 0xac) = uVar3;
    *(undefined4 *)(this + 0xb0) = uVar3;
    if (*(int *)(this + 0xa4) == 1) {
      iVar4 = 0;
    }
    else {
      iVar4 = *(int *)(this + 0xf8) + -1;
    }
    *(int *)(this + 0xdc) = iVar4;
    uVar3 = RandomRangeFloat(0.05,1.0);
    *(undefined4 *)(this + 0xb4) = uVar3;
    if (0 < *(int *)(this + 0xfc)) {
      BVar2 = this[0xd4];
      lVar8 = *(long *)(this + 0x120);
      iVar4 = 0;
      do {
        if (BVar2 != (Background_Party)0x0) {
          *(int *)(*(long *)(this + 0x108) +
                  (long)((int)((ulong)*(undefined8 *)(this + 0xd8) >> 0x20) +
                        *(int *)(this + 0xf8) * iVar4) * 4) = (int)*(undefined8 *)(this + 0xd8);
        }
        iVar5 = *(int *)(this + 0xfc);
        iVar6 = *(int *)(this + 0xf8) * iVar4;
        iVar4 = iVar4 + 1;
        *(undefined4 *)(lVar8 + (long)(*(int *)(this + 0xdc) + iVar6) * 4) = 0x3f800000;
      } while (iVar4 < iVar5);
    }
    break;
  case 2:
  case 4:
    *(undefined4 *)(this + 0xa8) = 0x42c80000;
    iVar4 = RandomRange(0x40,0xff);
    iVar5 = RandomRange(0x40,0xff);
    iVar6 = RandomRange(0x40,0xff);
    *(int *)(this + 0xd8) = iVar5 * 0x10000 + iVar4 * 0x100 + iVar6 * 0x1000000;
    uVar3 = RandomRangeFloat(0.3,1.0);
    *(undefined4 *)(this + 0xac) = uVar3;
    *(undefined4 *)(this + 0xb0) = uVar3;
    if (*(int *)(this + 0xa4) == 2) {
      iVar4 = 0;
    }
    else {
      iVar4 = *(int *)(this + 0xfc) + -1;
    }
    *(int *)(this + 0xdc) = iVar4;
    uVar3 = RandomRangeFloat(0.05,1.0);
    iVar4 = *(int *)(this + 0xf8);
    *(undefined4 *)(this + 0xb4) = uVar3;
    if (0 < iVar4) {
      BVar2 = this[0xd4];
      lVar8 = *(long *)(this + 0x120);
      iVar5 = 0;
      do {
        if (BVar2 != (Background_Party)0x0) {
          *(int *)(*(long *)(this + 0x108) +
                  (long)(iVar5 + iVar4 * (int)((ulong)*(undefined8 *)(this + 0xd8) >> 0x20)) * 4) =
               (int)*(undefined8 *)(this + 0xd8);
          iVar4 = *(int *)(this + 0xf8);
        }
        iVar6 = iVar5 + iVar4 * *(int *)(this + 0xdc);
        iVar5 = iVar5 + 1;
        *(undefined4 *)(lVar8 + (long)iVar6 * 4) = 0x3f800000;
      } while (iVar5 < iVar4);
    }
    break;
  case 5:
    iVar4 = RandomRange(0x40,0xff);
    iVar5 = RandomRange(0x40,0xff);
    iVar6 = RandomRange(0x40,0xff);
    *(int *)(this + 0xd8) = iVar5 * 0x10000 + iVar4 * 0x100 + iVar6 * 0x1000000;
  case 0:
    uVar3 = RandomRangeFloat(1.0,10.0);
    *(undefined4 *)(this + 0xa8) = uVar3;
    uVar3 = RandomRangeFloat(0.1,2.0);
    *(undefined4 *)(this + 0xb4) = uVar3;
    break;
  case 6:
  case 7:
    *(undefined4 *)(this + 0xa8) = 0x42c80000;
    iVar4 = RandomRange(0x40,0xff);
    iVar5 = RandomRange(0x40,0xff);
    iVar6 = RandomRange(0x40,0xff);
    *(int *)(this + 0xd8) = iVar5 * 0x10000 + iVar4 * 0x100 + iVar6 * 0x1000000;
    uVar3 = RandomRangeFloat(0.3,1.0);
    *(undefined4 *)(this + 0xac) = uVar3;
    *(undefined4 *)(this + 0xb0) = uVar3;
    if (*(int *)(this + 0xa4) == 7) {
      iVar4 = *(int *)(this + 0xf8);
      iVar11 = *(int *)(this + 0xfc);
      iVar5 = iVar4 + 2;
      iVar6 = iVar11 + 2;
      if (-1 < iVar4 + 1) {
        iVar5 = iVar4 + 1;
      }
      if (-1 < iVar11 + 1) {
        iVar6 = iVar11 + 1;
      }
      iVar4 = iVar6 >> 1;
      if (iVar5 >> 1 <= iVar6 >> 1) {
        iVar4 = iVar5 >> 1;
      }
      iVar4 = iVar4 + -1;
    }
    else {
      iVar4 = 0;
    }
    *(int *)(this + 0xdc) = iVar4;
    uVar3 = RandomRangeFloat(0.05,1.0);
    *(undefined4 *)(this + 0xb4) = uVar3;
    if (0 < *(int *)(this + 0xfc)) {
      uVar10 = *(ulong *)(this + 0xf8);
      uVar7 = 0;
      uVar9 = uVar10 >> 0x20;
      uVar13 = uVar10 & 0xffffffff;
      uVar15 = uVar10 & 0xffffffff;
      uVar17 = uVar10 & 0xffffffff;
      uVar20 = uVar10 & 0xffffffff;
      do {
        if (0 < (int)uVar20) {
          uVar12 = 0;
          uVar14 = uVar13;
          uVar16 = uVar15;
          uVar18 = uVar17;
          uVar19 = uVar9;
          uVar21 = uVar20;
          do {
            iVar4 = (int)uVar14;
            uVar1 = *(uint *)(this + 0xdc);
            if (((((uVar12 == uVar1) || (uVar12 == ((int)uVar21 + -1) - uVar1)) &&
                 ((int)uVar1 <= (int)uVar7)) && ((int)uVar7 <= (int)((int)uVar19 + ~uVar1))) ||
               (((uVar7 == uVar1 || (uVar7 == (int)uVar19 + ~uVar1)) &&
                (((int)uVar1 <= (int)uVar12 && ((int)uVar12 <= (int)((int)uVar18 + ~uVar1))))))) {
              if (this[0xd4] != (Background_Party)0x0) {
                *(undefined4 *)
                 (*(long *)(this + 0x108) + (long)(int)(uVar12 + uVar7 * (int)uVar16) * 4) =
                     *(undefined4 *)(this + 0xd8);
                iVar4 = *(int *)(this + 0xf8);
                uVar9 = (ulong)*(uint *)(this + 0xfc);
              }
              *(undefined4 *)(*(long *)(this + 0x120) + (long)(int)(uVar12 + uVar7 * iVar4) * 4) =
                   0x3f800000;
              uVar10 = *(ulong *)(this + 0xf8);
            }
            uVar12 = uVar12 + 1;
            uVar19 = uVar10 >> 0x20;
            uVar14 = uVar10 & 0xffffffff;
            uVar16 = uVar10 & 0xffffffff;
            uVar18 = uVar10 & 0xffffffff;
            uVar21 = uVar10 & 0xffffffff;
            uVar13 = uVar10 & 0xffffffff;
            uVar15 = uVar10 & 0xffffffff;
            uVar17 = uVar10 & 0xffffffff;
            uVar20 = uVar10 & 0xffffffff;
          } while ((int)uVar12 < (int)uVar10);
        }
        uVar7 = uVar7 + 1;
      } while ((int)uVar7 < (int)uVar9);
    }
    break;
  case 9:
  case 10:
    iVar4 = RandomRange(0x40,0xff);
    iVar5 = RandomRange(0x40,0xff);
    iVar6 = RandomRange(0x40,0xff);
    *(int *)(this + 0xd8) = iVar5 * 0x10000 + iVar4 * 0x100 + iVar6 * 0x1000000;
    uVar3 = RandomRangeFloat(1.0,10.0);
    *(undefined4 *)(this + 0xa8) = uVar3;
    uVar3 = RandomRangeFloat(0.05,1.0);
    *(undefined4 *)(this + 0xb4) = uVar3;
    if (0 < *(int *)(this + 0xfc)) {
      iVar5 = *(int *)(this + 0xf8);
      iVar6 = *(int *)(this + 0xfc);
      iVar4 = 0;
      do {
        if (0 < iVar5) {
          iVar11 = 0;
          do {
            if ((iVar4 + iVar11) % 2 == *(int *)(this + 0xa4) + -9) {
              if (this[0xd4] != (Background_Party)0x0) {
                *(undefined4 *)(*(long *)(this + 0x108) + (long)(iVar11 + iVar4 * iVar5) * 4) =
                     *(undefined4 *)(this + 0xd8);
                iVar5 = *(int *)(this + 0xf8);
                iVar6 = *(int *)(this + 0xfc);
              }
              *(undefined4 *)(*(long *)(this + 0x120) + (long)(iVar11 + iVar4 * iVar5) * 4) =
                   0x3f800000;
            }
            iVar11 = iVar11 + 1;
          } while (iVar11 < iVar5);
        }
        iVar4 = iVar4 + 1;
      } while (iVar4 < iVar6);
    }
  }
  return;
}

