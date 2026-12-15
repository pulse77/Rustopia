
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Fish::Render() */

void __thiscall Fish::Render(Fish *this)

{
  int iVar1;
  long lVar2;
  undefined8 uVar3;
  TileSheetManager *this_00;
  long lVar4;
  ItemInfoManager *this_01;
  long lVar5;
  long lVar6;
  TileExtra *this_02;
  char cVar7;
  int iVar8;
  ushort uVar9;
  long lVar10;
  long *plVar11;
  ushort uVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  undefined8 local_f0;
  float local_e8;
  float fStack_e4;
  undefined4 local_e0;
  undefined4 local_dc;
  undefined8 local_d8;
  float local_d0;
  float fStack_cc;
  undefined4 local_c8;
  undefined4 local_c4;
  undefined8 local_c0;
  float local_b8;
  float fStack_b4;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined1 auStack_a0 [8];
  long local_98;
  
  lVar2 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  if (this[0x24] == (Fish)0x0) goto LAB_00b33090;
  uVar3 = GetCamera();
  local_a8 = *(undefined4 *)this;
  local_a4 = *(undefined4 *)(this + 4);
  WorldCamera::WorldToScreen(auStack_a0,uVar3,&local_a8);
  this_00 = (TileSheetManager *)GetTileSheetManager();
  lVar4 = TileSheetManager::GetTileSheetByID(this_00,(ushort)*(undefined4 *)(this + 0x2c),false);
  this_01 = (ItemInfoManager *)GetItemInfoManager();
  lVar5 = ItemInfoManager::GetItemByIDSafe(this_01,*(int *)(this + 0x2c));
  if ((lVar4 == 0) || (lVar5 == 0)) goto LAB_00b33090;
  lVar6 = GetTileMap();
  lVar10 = *(long *)(lVar6 + 0x18);
  lVar6 = (long)*(int *)(this + 0x30) + (long)*(int *)(lVar6 + 8) * (long)*(int *)(this + 0x34);
  if (lVar10 + lVar6 * 0x80 == 0) goto LAB_00b33090;
  fVar13 = 30.0 - ABS(*(float *)(this + 8));
  if (fVar13 <= 0.0) {
    fVar13 = 0.0;
  }
  fVar16 = *(float *)(this + 0x18);
  fVar13 = (float)SinPulseByMS((int)(fVar13 + 10.0) * 100);
  fVar17 = *(float *)(this + 0x18);
  fVar14 = 30.0 - ABS(*(float *)(this + 0xc));
  if (fVar14 <= 0.0) {
    fVar14 = 0.0;
  }
  fVar14 = (float)SinPulseByMS((int)(fVar14 + 5.0) * 100);
  if ((*(int *)(lVar5 + 0x28) == 0x20) || (uVar9 = 0, *(int *)(lVar5 + 0x28) == 4)) {
    iVar8 = (int)(160.0 - ABS(*(float *)(this + 8))) * 3;
    iVar1 = 0x14;
    if (0x13 < iVar8) {
      iVar1 = iVar8;
    }
    iVar8 = 400;
    if (iVar1 < 0x191) {
      iVar8 = iVar1;
    }
    fVar15 = (float)SinPulseByMS(iVar8);
    uVar9 = (ushort)(0.0 < fVar15);
  }
  plVar11 = (long *)(lVar10 + lVar6 * 0x80 + 0x28);
  this_02 = (TileExtra *)*plVar11;
  if ((this_02 == (TileExtra *)0x0) || (this_02[8] != (TileExtra)0x3d)) {
    uVar12 = 0;
    cVar7 = '\0';
  }
  else {
    TileExtra::GetGrowth(this_02);
    lVar6 = *plVar11;
    if (*(char *)(lVar6 + 8) == '=') {
      lVar6 = *(long *)(lVar6 + 0x80);
    }
    else {
      lVar6 = 0;
    }
    if (*(char *)(lVar6 + 0x11) == '\0') {
      if (*(char *)(lVar6 + 0x10) == '\0') {
        uVar12 = (ushort)(*(int *)(lVar6 + 0x14) != 0);
      }
      else {
        uVar12 = 2;
      }
    }
    else {
      uVar12 = 3;
    }
    cVar7 = *(char *)(lVar6 + 0x24);
  }
  if ((*(int *)(lVar5 + 0x28) == 0x20) || (*(int *)(lVar5 + 0x28) == 4)) {
    uVar12 = uVar9 | uVar12 << 1;
  }
  fVar16 = fVar16 * (fVar13 * 0.03 + 1.0);
  fVar17 = fVar17 * (fVar14 * 0.03 + 1.0);
  if (cVar7 != '\0') {
    *(undefined4 *)(lVar4 + 0x38) = 1;
    uVar3 = GetCamera();
    local_b0 = *(undefined4 *)this;
    uVar9 = *(ushort *)(lVar5 + 0x30);
                    /* catch() { ... } // from try @ 00b328ec with catch @ 00b32d1c */
    local_ac = *(undefined4 *)(this + 4);
                    /* catch() { ... } // from try @ 00b3285c with catch @ 00b32d24 */
                    /* catch() { ... } // from try @ 00b32890 with catch @ 00b32d2c */
    fVar13 = (float)RandomRangeFloat(0.0,0.1);
    local_b8 = fVar16 * (fVar13 + 1.0);
    fStack_b4 = fVar17 * (fVar13 + 1.0);
                    /* catch() { ... } // from try @ 00b3298c with catch @ 00b32d50 */
                    /* catch() { ... } // from try @ 00b329fc with catch @ 00b32d88 */
    local_c0 = 0;
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)
               (*(float *)(this + 0x1c) * (float)(int)((uint)(*(float *)(this + 8) < 0.0) * -2 + 1))
               ,uVar3,lVar4,uVar12 + (uVar9 & 0xff),uVar9 >> 8,&local_b0,&local_b8,1,0x73ff4080,
               &local_c0,*(float *)(this + 8) < 0.0,0);
    *(undefined4 *)(lVar4 + 0x38) = 2;
  }
  iVar1 = *(int *)(this + 0x2c);
  iVar8 = 200;
  if (iVar1 < 0xdd8) {
                    /* catch() { ... } // from try @ 00b32848 with catch @ 00b32dc0 */
    if (iVar1 < 0xc9a) {
                    /* catch() { ... } // from try @ 00b32878 with catch @ 00b32dc8 */
      if (iVar1 < 0xc96) {
        switch(iVar1) {
        case 0xbd2:
          iVar8 = 0x1e;
          break;
        case 0xbd3:
        case 0xbd4:
        case 0xbd5:
        case 0xbd7:
        case 0xbd9:
        case 0xbdb:
        case 0xbdd:
          break;
        case 0xbd6:
switchD_00b32de8_caseD_bd6:
          iVar8 = 0x32;
          break;
        case 0xbd8:
          iVar8 = 0x5a;
          break;
        case 0xbda:
          iVar8 = 0x78;
          break;
        case 0xbdc:
switchD_00b32de8_caseD_bdc:
          iVar8 = 0xa0;
          break;
        case 0xbde:
          iVar8 = 0x46;
          break;
        default:
          if (iVar1 == 3000) {
            iVar8 = 0xf;
          }
        }
      }
      else if (iVar1 == 0xc96) {
        iVar8 = 0x78;
      }
      else if (iVar1 == 0xc98) goto switchD_00b32e9c_caseD_d7a;
    }
    else if (iVar1 < 0xd6e) {
      if (iVar1 == 0xc9a) {
        iVar8 = 0xb4;
      }
      else if ((iVar1 == 0xd6a) || (iVar1 == 0xd6c)) goto switchD_00b32e9c_caseD_d7a;
    }
    else {
      switch(iVar1) {
      case 0xd7a:
switchD_00b32e9c_caseD_d7a:
        iVar8 = 0x96;
        break;
      case 0xd7b:
      case 0xd7d:
      case 0xd7e:
      case 0xd7f:
      case 0xd81:
        break;
      case 0xd7c:
      case 0xd80:
        iVar8 = 100;
        break;
      case 0xd82:
        goto switchD_00b32de8_caseD_bd6;
      default:
                    /* try { // try from 00b32f60 to 00c32f93 has its CatchHandler @ 00b32f60
                       catch() { ... } // from try @ 00b32f60 with catch @ 00b32f60
                       catch() { ... } // from try @ 00b32fb8 with catch @ 00b32f60
                       catch() { ... } // from try @ 00b330a8 with catch @ 00b32f60 */
        if ((iVar1 == 0xd6e) || (iVar1 == 0xd70)) goto switchD_00b32e9c_caseD_d7a;
      }
    }
  }
  else if (iVar1 < 0x154a) {
    if (iVar1 < 0xea2) {
      if (((iVar1 == 0xdd8) || (iVar1 == 0xdde)) || (iVar1 == 0xe24))
      goto switchD_00b32e9c_caseD_d7a;
    }
    else if (iVar1 < 0xeec) {
                    /* catch() { ... } // from try @ 00b328d8 with catch @ 00b32e10 */
      if (iVar1 == 0xea2) goto switchD_00b32e9c_caseD_d7a;
                    /* catch() { ... } // from try @ 00b32918 with catch @ 00b32e18 */
      if (iVar1 == 0xee6) goto switchD_00b32de8_caseD_bdc;
    }
    else if ((iVar1 == 0xeec) || (iVar1 == 0x13ec)) goto switchD_00b32e9c_caseD_d7a;
  }
  else if (iVar1 < 0x15ac) {
    if (iVar1 == 0x154a) goto switchD_00b32de8_caseD_bd6;
    if (iVar1 == 0x15a2) goto switchD_00b32de8_caseD_bdc;
    if (iVar1 == 0x15a6) goto LAB_00b32ee8;
  }
  else if (iVar1 < 0x15c6) {
                    /* catch() { ... } // from try @ 00b32974 with catch @ 00b32e60 */
                    /* catch() { ... } // from try @ 00b329e8 with catch @ 00b32e68 */
    if (iVar1 == 0x15ac) {
LAB_00b32ee8:
      iVar8 = 0x3c;
    }
    else {
                    /* catch() { ... } // from try @ 00b32a58 with catch @ 00b32e70 */
      if (iVar1 == 0x15b0) {
                    /* catch() { ... } // from try @ 00b32a6c with catch @ 00b32e78 */
        iVar8 = 0x78;
      }
    }
  }
  else if ((iVar1 == 0x15c6) || (iVar1 == 0x15cc)) {
    iVar8 = 0xbe;
  }
  if ((iVar8 <= *(int *)(this + 0x28)) && (this[0x25] != (Fish)0x0)) {
    *(undefined4 *)(lVar4 + 0x38) = 1;
    uVar3 = GetCamera();
    local_c8 = *(undefined4 *)this;
    uVar9 = *(ushort *)(lVar5 + 0x30);
                    /* try { // try from 00b32f94 to 00c32fa7 has its CatchHandler @ 00b332b4 */
    local_c4 = *(undefined4 *)(this + 4);
                    /* try { // try from 00b32fa8 to 00c32fb7 has its CatchHandler @ 00b332bc */
    fVar13 = (float)RandomRangeFloat(0.0,0.1);
                    /* try { // try from 00b32fb8 to 00c32fe7 has its CatchHandler @ 00b32f60 */
    local_d0 = fVar16 * (fVar13 + 1.0);
    fStack_cc = fVar17 * (fVar13 + 1.0);
                    /* try { // try from 00b32fe8 to 00c32ffb has its CatchHandler @ 00b33300 */
    local_d8 = 0;
                    /* try { // try from 00b33014 to 00c3301f has its CatchHandler @ 00b33308 */
    WorldCamera::RenderWithCameraAnim
              ((WorldCamera *)
               (*(float *)(this + 0x1c) * (float)(int)((uint)(*(float *)(this + 8) < 0.0) * -2 + 1))
               ,uVar3,lVar4,uVar12 + (uVar9 & 0xff),uVar9 >> 8,&local_c8,&local_d0,1,0xffff80,
               &local_d8,*(float *)(this + 8) < 0.0,0);
    *(undefined4 *)(lVar4 + 0x38) = 2;
  }
                    /* try { // try from 00b33020 to 00c3302b has its CatchHandler @ 00b33340 */
  uVar3 = GetCamera();
  local_e0 = *(undefined4 *)this;
  local_dc = *(undefined4 *)(this + 4);
                    /* try { // try from 00b33058 to 00c3306b has its CatchHandler @ 00b333ac */
                    /* try { // try from 00b3306c to 00c3307f has its CatchHandler @ 00b33274 */
  local_f0 = 0;
  local_e8 = fVar16;
  fStack_e4 = fVar17;
                    /* try { // try from 00b33080 to 00c33093 has its CatchHandler @ 00b333b4 */
  WorldCamera::RenderWithCameraAnim
            ((WorldCamera *)
             (*(float *)(this + 0x1c) * (float)(int)((uint)(*(float *)(this + 8) < 0.0) * -2 + 1)),
             uVar3,lVar4,uVar12 + (*(ushort *)(lVar5 + 0x30) & 0xff),*(ushort *)(lVar5 + 0x30) >> 8,
             &local_e0,&local_e8,1,0xffffffff,&local_f0,*(float *)(this + 8) < 0.0,0);
LAB_00b33090:
                    /* try { // try from 00b33098 to 00c330a7 has its CatchHandler @ 00b3327c */
  if (lVar2 == local_98) {
                    /* try { // try from 00b330a8 to 00c334d7 has its CatchHandler @ 00b32f60 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

