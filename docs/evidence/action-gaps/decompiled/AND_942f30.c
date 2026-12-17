
/* WARNING: Removing unreachable block (ram,0x00945128) */
/* WARNING: Removing unreachable block (ram,0x009457e4) */
/* WARNING: Removing unreachable block (ram,0x00945688) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* TileExtra::Serialize(unsigned char*, int&, bool, World*, bool, Tile*) */

void __thiscall
TileExtra::Serialize
          (TileExtra *this,uchar *param_1,int *param_2,bool param_3,World *param_4,bool param_5,
          Tile *param_6)

{
  long *plVar1;
  bool bVar2;
  char cVar3;
  bool bVar4;
  short sVar5;
  undefined4 uVar6;
  int iVar7;
  uint uVar8;
  BaseApp *pBVar9;
  undefined8 *puVar10;
  ItemInfoManager *this_00;
  TileExtra TVar11;
  ushort uVar12;
  long lVar13;
  TileExtra *pTVar14;
  long lVar15;
  int *piVar16;
  int iVar17;
  ulong uVar18;
  uchar *puVar19;
  ulong uVar20;
  ulong uVar21;
  long *plVar22;
  int iVar23;
  long *plVar24;
  vector<CommandData,std::allocator<CommandData>> *this_01;
  vector<int,std::allocator<int>> *pvVar25;
  long local_b0;
  undefined1 *local_a8;
  ushort auStack_9e [9];
  ushort local_8c;
  short local_8a;
  short local_88;
  short local_86;
  short local_84;
  short local_82;
  short local_80;
  short local_7e;
  short local_7c;
  ushort local_7a [4];
  short local_72;
  short local_6c;
  long local_68;
  
  lVar13 = ___stack_chk_guard;
                    /* try { // try from 00942f54 to 00a42f83 has its CatchHandler @ 00942f88 */
  local_68 = ___stack_chk_guard;
  local_a8 = &DAT_016128e8;
                    /* catch() { ... } // from try @ 00942f54 with catch @ 00942f88 */
                    /* catch() { ... } // from try @ 00942dec with catch @ 00942f8c */
                    /* catch() { ... } // from try @ 00942db4 with catch @ 00942f90 */
  FinalizeGrowth(this,0);
  bVar4 = !param_5;
  bVar2 = !param_3;
                    /* catch() { ... } // from try @ 00942f1c with catch @ 00942fa4 */
                    /* catch() { ... } // from try @ 00943188 with catch @ 00942fa8 */
  if ((!bVar2 && !bVar4) && (uVar8 = (byte)this[8] - 6, uVar8 < 0x3b)) {
    if ((1L << ((ulong)uVar8 & 0x3f) & 0xc3U) != 0) {
      param_1[*param_2] = '\x02';
      *param_2 = *param_2 + 1;
      MemorySerialize((string *)(this + 0x18),param_1,param_2,true);
                    /* try { // try from 00943000 to 00a43027 has its CatchHandler @ 00943100 */
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xc);
      *param_2 = *param_2 + 4;
      *(undefined4 *)(this + 0x28) = 0;
      goto LAB_00945628;
    }
    if ((ulong)uVar8 != 0x3a) goto LAB_0094305c;
    param_1[*param_2] = '8';
    *param_2 = *param_2 + 1;
    MemorySerialize((string *)(this + 0x18),param_1,param_2,true);
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    goto LAB_00945564;
  }
LAB_0094305c:
  if (param_3) {
    *(TileExtra *)(param_1 + *param_2) = this[8];
                    /* try { // try from 0094306c to 00a4309b has its CatchHandler @ 00943194 */
    TVar11 = this[8];
  }
  else {
    TVar11 = *(TileExtra *)(param_1 + *param_2);
    this[8] = TVar11;
  }
  *param_2 = *param_2 + 1;
  if (0x4a < (byte)TVar11) {
    LogMsg("Bad type of %d detected in tileextra");
    TVar11 = this[8];
  }
  switch(TVar11) {
  case (TileExtra)0x1:
    if (param_5) {
      if (param_3) {
        if ((param_6 == (Tile *)0x0) ||
           ((sVar5 = Tile::GetItemID(param_6), sVar5 != 0x692 &&
            (sVar5 = Tile::GetItemID(param_6), sVar5 != 0x126e)))) {
          if (*(long *)(*(long *)(this + 0x10) + -0x18) == 0) {
            FUN_010f1568(&local_b0,this + 0x18);
            uVar18 = FUN_010eeeb4(&local_b0,0x3a,0);
            if (uVar18 != 0xffffffffffffffff) {
              if (*(ulong *)(local_b0 + -0x18) < uVar18) {
                    /* WARNING: Subroutine does not return */
                FUN_010ec6f4("%s: __pos (which is %zu) > this->size() (which is %zu)",
                             "basic_string::erase",uVar18);
              }
              FUN_010efcf8(&local_b0,uVar18,*(ulong *)(local_b0 + -0x18) - uVar18,0);
              FUN_010ee814(&local_b0,"...",3);
            }
            MemorySerialize((string *)&local_b0,param_1,param_2,true);
            if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
              piVar16 = (int *)(local_b0 + -8);
              do {
                iVar7 = *piVar16;
                cVar3 = '\x01';
                bVar4 = (bool)ExclusiveMonitorPass(piVar16,0x10);
                if (bVar4) {
                  *piVar16 = iVar7 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar7 < 1) {
                operator_delete((undefined8 *)(local_b0 + -0x18));
              }
            }
          }
          else {
            MemorySerialize((string *)(this + 0x10),param_1,param_2,true);
          }
        }
        else {
          MemorySerialize((string *)(this + 0x18),param_1,param_2,true);
        }
        goto LAB_009440f8;
      }
                    /* catch() { ... } // from try @ 00944c44 with catch @ 00944d40 */
      MemorySerialize((string *)(this + 0x18),param_1,param_2,false);
      pTVar14 = (TileExtra *)(param_1 + *param_2);
    }
    else {
      if (param_6 != (Tile *)0x0) {
        lVar15 = GetItemInfoManager();
        uVar18 = IsMainDoor((ItemInfo *)
                            (*(long *)(lVar15 + 8) + (ulong)*(ushort *)(param_6 + 4) * 0x198));
        if ((uVar18 & 1) != 0) {
          FUN_010f01cc(this + 0x18,&DAT_0111e979,4);
          FUN_010f01cc(this + 0x10,"",0);
          FUN_010f01cc(this + 0x20,"",0);
        }
      }
      MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
      MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
      MemorySerialize((string *)(this + 0x20),param_1,param_2,param_3);
LAB_009440f8:
      pTVar14 = (TileExtra *)(param_1 + *param_2);
      if (param_3) {
        *pTVar14 = this[9];
        goto LAB_00944d5c;
      }
    }
    this[9] = *pTVar14;
    goto LAB_00944d5c;
  case (TileExtra)0x2:
    if ((param_6 == (Tile *)0x0) || (uVar18 = Tile::IsPathMarker(param_6), (uVar18 & 1) == 0)) {
      MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    }
    else if (bVar2 || bVar4) {
      MemorySerialize((string *)(this + 0x20),param_1,param_2,param_3);
    }
    else {
      FUN_010f01cc(&local_a8,"",0);
                    /* catch() { ... } // from try @ 0094501c with catch @ 009450e8 */
      MemorySerialize((string *)&local_a8,param_1,param_2,true);
    }
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xc);
    }
    else {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + *param_2);
    }
    goto LAB_00945398;
  case (TileExtra)0x3:
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0xc);
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 1));
    }
    iVar17 = *param_2;
    iVar7 = iVar17 + 4;
    *param_2 = iVar7;
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar23 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar23;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar23 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar17 + 8;
      uVar21 = (ulong)iVar23;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
                    /* try { // try from 00944cb0 to 00a44cb7 has its CatchHandler @ 00944cbc */
    if (0 < iVar23) {
                    /* try { // try from 00944cb8 to 00a44cef has its CatchHandler @ 00944ba0 */
                    /* catch() { ... } // from try @ 00944cb0 with catch @ 00944cbc */
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar23 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x4:
    lVar15 = (long)*param_2;
    if (param_3) {
      uVar6 = *(undefined4 *)(this + 0x2c);
      goto LAB_009434e8;
    }
LAB_009445a0:
    uVar6 = *(undefined4 *)(param_1 + lVar15);
LAB_009445a4:
    *(undefined4 *)(this + 0x2c) = uVar6;
LAB_009445b4:
    iVar7 = *param_2;
    *param_2 = iVar7 + 4;
    this[0x30] = *(TileExtra *)(param_1 + (iVar7 + 4));
    goto LAB_00944d5c;
  case (TileExtra)0x6:
  case (TileExtra)0x7:
  case (TileExtra)0xc:
  case (TileExtra)0xd:
                    /* try { // try from 009430cc to 00a430db has its CatchHandler @ 00943100 */
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x20),param_1,param_2,param_3);
                    /* catch() { ... } // from try @ 00943000 with catch @ 00943100
                       catch() { ... } // from try @ 009430cc with catch @ 00943100 */
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
    }
    iVar7 = *param_2 + 1;
                    /* try { // try from 00943188 to 00a4319f has its CatchHandler @ 00942fa8 */
    goto LAB_00943e68;
  case (TileExtra)0x8:
  case (TileExtra)0x10:
    iVar7 = *param_2;
joined_r0x009432a8:
    if (param_3) {
                    /* catch() { ... } // from try @ 009431ec with catch @ 009432b0 */
      *(TileExtra *)(param_1 + iVar7) = this[0x30];
    }
    else {
      this[0x30] = *(TileExtra *)(param_1 + iVar7);
    }
    goto LAB_00944d5c;
  case (TileExtra)0x9:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x2c);
    }
    else {
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 4;
    sVar5 = Tile::GetItemID(param_6);
    if (sVar5 == 0x14c6) goto switchD_009430bc_caseD_28;
    break;
  case (TileExtra)0xa:
    lVar15 = (long)*param_2;
    if (!param_3) {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + lVar15);
      goto LAB_009445b4;
    }
    uVar6 = *(undefined4 *)(this + 0xc);
    goto LAB_009434e8;
  case (TileExtra)0xb:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xc);
    }
    else {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 4;
    MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    break;
  case (TileExtra)0xe:
    MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0x28);
      *param_2 = *param_2 + 4;
      AvatarData::GetClothingSetAsUint16(*(AvatarData **)(this + 0x68),&local_8c);
      AvatarData::SetSkinColor(*(AvatarData **)(this + 0x68),0xb4b4b4ff);
      MemorySerializeRaw((uchar *)&local_8c,param_1,0x12,param_2,true);
      uVar12 = *(ushort *)(param_4 + 8);
      if ((((((local_8c == 0x1650) && (3 < uVar12)) || ((local_8a == 0x1650 && (3 < uVar12)))) ||
           (((local_88 == 0x1650 && (3 < uVar12)) || ((local_86 == 0x1650 && (3 < uVar12)))))) ||
          ((((local_84 == 0x1650 && (3 < uVar12)) || ((local_82 == 0x1650 && (3 < uVar12)))) ||
           (((local_80 == 0x1650 && (3 < uVar12)) || ((local_7e == 0x1650 && (3 < uVar12)))))))) ||
         ((local_7c == 0x1650 && (3 < uVar12)))) {
        *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(*(long *)(this + 0x68) + 0x20);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(*(long *)(this + 0x68) + 0x24);
        goto LAB_00945398;
      }
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + (iVar7 + 1));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      AvatarData::SetClothingSetWithItemIDs
                (*(AvatarData **)(this + 0x68),(ushort *)(param_1 + (iVar7 + 4)));
      AvatarData::SetSkinColor(*(AvatarData **)(this + 0x68),0xb4b4b4ff);
      *param_2 = *param_2 + 0x12;
      iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),0);
                    /* try { // try from 009449c0 to 00a44a03 has its CatchHandler @ 009449c0
                       catch() { ... } // from try @ 009449c0 with catch @ 009449c0
                       catch() { ... } // from try @ 00944a18 with catch @ 009449c0 */
                    /* try { // try from 00944a04 to 00a44a17 has its CatchHandler @ 00944ae8 */
      if (((((iVar7 == 0x1650) && (3 < *(ushort *)(param_4 + 8))) ||
           (((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),1), iVar7 == 0x1650 &&
             (3 < *(ushort *)(param_4 + 8))) ||
            ((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),2), iVar7 == 0x1650 &&
             (3 < *(ushort *)(param_4 + 8))))))) ||
          (((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),3), iVar7 == 0x1650 &&
            (3 < *(ushort *)(param_4 + 8))) ||
           ((((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),4), iVar7 == 0x1650 &&
              (3 < *(ushort *)(param_4 + 8))) ||
             ((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),5), iVar7 == 0x1650 &&
              (3 < *(ushort *)(param_4 + 8))))) ||
            ((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),6), iVar7 == 0x1650 &&
             (3 < *(ushort *)(param_4 + 8))))))))) ||
         (((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),7), iVar7 == 0x1650 &&
           (3 < *(ushort *)(param_4 + 8))) ||
          ((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),8), iVar7 == 0x1650 &&
           (3 < *(ushort *)(param_4 + 8))))))) {
        uVar8 = *(uint *)(param_1 + *param_2);
        *param_2 = *param_2 + 4;
                    /* try { // try from 00944a18 to 00a44b9f has its CatchHandler @ 009449c0 */
        lVar15 = *(long *)(this + 0x68);
        *(uint *)(lVar15 + 0x20) = *(uint *)(lVar15 + 0x20) | uVar8;
        uVar8 = *(uint *)(param_1 + *param_2);
        *param_2 = *param_2 + 4;
        *(uint *)(lVar15 + 0x24) = *(uint *)(lVar15 + 0x24) | uVar8;
      }
    }
    break;
  case (TileExtra)0xf:
  case (TileExtra)0x1b:
  case (TileExtra)0x26:
  case (TileExtra)0x27:
  case (TileExtra)0x32:
  case (TileExtra)0x39:
switchD_009430bc_caseD_f:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x2c);
    }
    else {
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + *param_2);
    }
    goto LAB_00945398;
  case (TileExtra)0x12:
  case (TileExtra)0x1a:
    if (!param_3) {
      this[9] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2 + 1;
LAB_00944a6c:
      *param_2 = iVar7;
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + iVar7);
      goto LAB_00945398;
    }
                    /* try { // try from 00943158 to 00a43187 has its CatchHandler @ 00943198 */
    *(TileExtra *)(param_1 + *param_2) = this[9];
    iVar7 = *param_2 + 1;
    goto LAB_0094394c;
  case (TileExtra)0x13:
    if (param_3) {
      AvatarData::GetClothingSetAsUint16(*(AvatarData **)(this + 0x68),auStack_9e);
      MemorySerializeRaw((uchar *)auStack_9e,param_1,0x12,param_2,true);
    }
    else {
      AvatarData::SetClothingSetWithItemIDs
                (*(AvatarData **)(this + 0x68),(ushort *)(param_1 + *param_2));
      *param_2 = *param_2 + 0x12;
      pBVar9 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar9);
      uVar6 = GetTick();
      *(undefined4 *)(this + 0x28) = uVar6;
    }
    break;
  case (TileExtra)0x14:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    if (!param_5) {
      pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
      lVar15 = *(long *)pvVar25;
      iVar7 = *param_2;
      uVar18 = *(long *)(this + 0x58) - lVar15;
      if (param_3) {
        iVar17 = (int)(uVar18 >> 2);
        *(int *)(param_1 + iVar7) = iVar17;
        *param_2 = *param_2 + 4;
      }
      else {
        iVar17 = *(int *)(param_1 + iVar7);
                    /* try { // try from 0094501c to 00a45027 has its CatchHandler @ 009450e8 */
        uVar18 = (long)uVar18 >> 2;
        *param_2 = iVar7 + 4;
        uVar21 = (ulong)iVar17;
                    /* try { // try from 00945028 to 00a4514b has its CatchHandler @ 00944da4 */
        if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
          if (uVar21 < uVar18) {
            *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
          }
        }
        else {
          std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
        }
      }
      if (0 < iVar17) {
        MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar17 << 2,param_2,param_3);
      }
    }
    break;
  case (TileExtra)0x15:
                    /* try { // try from 0094333c to 00a43357 has its CatchHandler @ 009431a0 */
                    /* catch() { ... } // from try @ 00943264 with catch @ 00943348 */
                    /* catch() { ... } // from try @ 0094322c with catch @ 0094334c */
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
                    /* catch() { ... } // from try @ 0094330c with catch @ 00943350 */
    if (!param_3) {
      *(undefined4 *)(this + 0xc) = 0;
      lVar15 = (long)*param_2;
      goto LAB_009445a0;
    }
                    /* catch() { ... } // from try @ 009432d4 with catch @ 00943354 */
    lVar15 = (long)*param_2;
    uVar6 = *(undefined4 *)(this + 0x2c);
    goto LAB_009434e8;
  case (TileExtra)0x16:
    if (!param_3) {
      *(undefined4 *)(this + 0xc) = 0;
    }
    break;
  case (TileExtra)0x17:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xc);
    }
    else {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + *param_2);
    }
    iVar7 = *param_2 + 4;
LAB_00943e68:
    *param_2 = iVar7;
    *(undefined4 *)(this + 0x28) = 0;
    break;
  case (TileExtra)0x18:
    if (((bVar2 || bVar4) || (-1 < *(int *)(this + 0xc))) ||
       ((uint)-*(int *)(this + 0xc) <= *(uint *)(this + 0x2c))) {
      if (!param_3) {
        *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + *param_2);
                    /* catch() { ... } // from try @ 00944a04 with catch @ 00944ae8 */
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        puVar19 = param_1 + (iVar7 + 4);
        goto LAB_00944afc;
      }
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x28);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      puVar19 = param_1 + (iVar7 + 4);
LAB_00943cec:
      *(undefined4 *)puVar19 = *(undefined4 *)(this + 0xc);
    }
    else {
      puVar19 = param_1 + *param_2;
      puVar19[0] = '\0';
      puVar19[1] = '\0';
      puVar19[2] = '\0';
      puVar19[3] = '\0';
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      puVar19 = param_1 + (iVar7 + 4);
      if (param_3) goto LAB_00943cec;
LAB_00944afc:
      *(undefined4 *)(this + 0xc) = *(undefined4 *)puVar19;
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (!param_5) {
      if (param_3) {
        *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0x2c);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
      }
      else {
        *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + iVar7);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
      }
                    /* try { // try from 00944cf0 to 00a44cfb has its CatchHandler @ 00944d70 */
      *param_2 = *param_2 + 4;
                    /* try { // try from 00944cfc to 00a44da3 has its CatchHandler @ 00944ba0 */
      if (0x1d < RT_SERVER_PROTOCOL && bVar2) {
        if (*(int *)(this + 0x2c) == 0) {
          Tile::RemoveFlag(param_6,0x40);
        }
        else {
          Tile::SetFlag(param_6,0x40);
        }
        if (*(int *)(this + 0x34) < 1) {
          Tile::RemoveFlag(param_6,0x200);
        }
        else {
          Tile::SetFlag(param_6,0x200);
        }
      }
    }
    break;
  case (TileExtra)0x19:
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
    }
    iVar17 = *param_2;
    iVar7 = iVar17 + 1;
    *param_2 = iVar7;
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar23 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar23;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar23 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar17 + 5;
      uVar21 = (ulong)iVar23;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar23) {
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar23 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x1c:
    if (!param_3) {
      this[9] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      uVar6 = *(undefined4 *)(param_1 + (iVar7 + 1));
      goto LAB_009445a4;
    }
    *(TileExtra *)(param_1 + *param_2) = this[9];
    iVar7 = *param_2;
    *param_2 = iVar7 + 1;
    *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0x2c);
    goto LAB_00943b08;
  case (TileExtra)0x1d:
    if (!param_3) {
      pBVar9 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar9);
      uVar6 = GetTick();
      *(undefined4 *)(this + 0x28) = uVar6;
      *(undefined4 *)(this + 0x2c) = 600;
    }
    break;
  case (TileExtra)0x1e:
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[0x30];
      iVar7 = *param_2 + 1;
LAB_009438c8:
      *param_2 = iVar7;
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0xc);
    }
    else {
      this[0x30] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2 + 1;
LAB_00944d78:
      *param_2 = iVar7;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + iVar7);
    }
    goto LAB_00945398;
  case (TileExtra)0x1f:
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 1;
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x2c);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(TileExtra *)(param_1 + (iVar7 + 4)) = this[0x30];
    }
    else {
                    /* catch() { ... } // from try @ 00944394 with catch @ 009445d0 */
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      this[0x30] = *(TileExtra *)(param_1 + (iVar7 + 4));
    }
    iVar7 = *param_2 + 1;
    *param_2 = iVar7;
    if (param_3) {
                    /* catch() { ... } // from try @ 0094432c with catch @ 00944628 */
      *(undefined4 *)(param_1 + iVar7) = **(undefined4 **)(this + 0x78);
                    /* catch() { ... } // from try @ 00944354 with catch @ 00944630 */
    }
    else {
      **(undefined4 **)(this + 0x78) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x78) + 4);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x78) + 4) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
                    /* catch() { ... } // from try @ 009443fc with catch @ 00944678 */
    if (param_3) {
                    /* catch() { ... } // from try @ 00944424 with catch @ 00944680 */
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x78) + 8);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x78) + 8) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x78) + 0xc);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x78) + 0xc) = *(undefined4 *)(param_1 + iVar7);
    }
    goto LAB_00945398;
  case (TileExtra)0x20:
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    iVar7 = *param_2;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar17 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar17;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar17 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar7 + 4;
      uVar21 = (ulong)iVar17;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar17) {
                    /* try { // try from 00944da4 to 00a44f1b has its CatchHandler @ 00944da4
                       catch() { ... } // from try @ 00944da4 with catch @ 00944da4
                       catch() { ... } // from try @ 00944f28 with catch @ 00944da4
                       catch() { ... } // from try @ 00945028 with catch @ 00944da4 */
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar17 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x21:
    if (((param_6 == (Tile *)0x0) || (!param_5)) ||
       (sVar5 = Tile::GetItemID(param_6), sVar5 == 0xd42)) {
      MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    }
    break;
  case (TileExtra)0x22:
    if (!param_5) {
      if (param_3) {
        *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x2c);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
      }
      else {
        *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + *param_2);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
      }
      goto LAB_00945398;
    }
    break;
  case (TileExtra)0x23:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    }
    else {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 4;
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    break;
  case (TileExtra)0x24:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    if (!param_3) {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
LAB_00944a50:
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2 + 4;
      goto LAB_00944a6c;
    }
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    goto LAB_00943930;
  case (TileExtra)0x25:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    iVar7 = *param_2;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar17 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar17;
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x2c);
      *param_2 = *param_2 + 4;
    }
    else {
      iVar17 = *(int *)(param_1 + iVar7);
      *param_2 = iVar7 + 4;
      uVar18 = (long)uVar18 >> 2;
      uVar21 = (ulong)iVar17;
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + (iVar7 + 4));
      *param_2 = *param_2 + 4;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar17) {
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar17 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x28:
  case (TileExtra)0x29:
  case (TileExtra)0x49:
    goto switchD_009430bc_caseD_28;
  case (TileExtra)0x2a:
    if (param_3) {
      param_1[*param_2] = '\0';
    }
    iVar7 = *param_2 + 1;
    *param_2 = iVar7;
    if (!param_5) goto joined_r0x009432a8;
    break;
  case (TileExtra)0x2b:
    if (!param_3) {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 4));
      goto LAB_00944a50;
    }
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    iVar7 = *param_2;
    *param_2 = iVar7 + 4;
    *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc);
LAB_00943930:
    iVar7 = *param_2;
    *param_2 = iVar7 + 4;
    *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x28);
    iVar7 = *param_2 + 4;
LAB_0094394c:
    *param_2 = iVar7;
    *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0x2c);
    goto LAB_00945398;
  case (TileExtra)0x2c:
    if (param_3) {
      *(TileExtra *)(param_1 + *param_2) = this[9];
                    /* try { // try from 009432d4 to 00a432df has its CatchHandler @ 00943354 */
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0xc);
    }
    else {
      this[9] = *(TileExtra *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 1));
    }
    iVar17 = *param_2;
    iVar7 = iVar17 + 4;
    *param_2 = iVar7;
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar23 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar23;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar23 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar17 + 8;
      uVar21 = (ulong)iVar23;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar23) {
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar23 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x2d:
    if (!param_5) {
      MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
      if (param_3) {
                    /* try { // try from 0094322c to 00a43237 has its CatchHandler @ 0094334c */
        *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x28);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x2c);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
                    /* try { // try from 00943264 to 00a43293 has its CatchHandler @ 00943348 */
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(TileExtra *)(param_1 + (iVar7 + 4)) = this[9];
      }
      else {
        *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + *param_2);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        this[9] = *(TileExtra *)(param_1 + (iVar7 + 4));
      }
      *param_2 = *param_2 + 1;
    }
    if (!param_3) {
      this[0x30] = (TileExtra)0x0;
    }
    break;
  case (TileExtra)0x2f:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    lVar15 = (long)*param_2;
    if (!param_3) {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + lVar15);
      goto LAB_009445b4;
    }
    uVar6 = *(undefined4 *)(this + 0x34);
LAB_009434e8:
    *(undefined4 *)(param_1 + lVar15) = uVar6;
LAB_00943b08:
    iVar7 = *param_2;
    *param_2 = iVar7 + 4;
    *(TileExtra *)(param_1 + (iVar7 + 4)) = this[0x30];
    goto LAB_00944d5c;
  case (TileExtra)0x30:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x2c);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x28);
      *param_2 = *param_2 + 4;
      AvatarData::GetClothingSetAsUint16(*(AvatarData **)(this + 0x68),local_7a);
      uVar6 = AvatarData::GetSkinColor(*(AvatarData **)(this + 0x68));
      *(undefined4 *)(param_1 + *param_2) = uVar6;
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(short *)(param_1 + (iVar7 + 4)) = local_72;
      iVar7 = *param_2;
      *param_2 = iVar7 + 2;
      *(ushort *)(param_1 + (iVar7 + 2)) = local_7a[0];
      iVar7 = *param_2;
      *param_2 = iVar7 + 2;
      *(short *)(param_1 + (iVar7 + 2)) = local_6c;
      iVar7 = *param_2;
      *param_2 = iVar7 + 2;
      uVar12 = *(ushort *)(param_4 + 8);
      if (((local_6c == 0x1650 || local_7a[0] == 0x1650) || local_72 == 0x1650) && (3 < uVar12)) {
        *(undefined4 *)(param_1 + (iVar7 + 2)) = *(undefined4 *)(*(long *)(this + 0x68) + 0x20);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(*(long *)(this + 0x68) + 0x24);
        *param_2 = *param_2 + 4;
        uVar12 = *(ushort *)(param_4 + 8);
      }
      if (8 < uVar12) {
        uVar6 = AvatarData::GetRoleSkinType(*(AvatarData **)(this + 0x68));
        *(undefined4 *)(param_1 + *param_2) = uVar6;
        goto LAB_00945398;
      }
    }
    else {
                    /* catch() { ... } // from try @ 00944460 with catch @ 009446c8 */
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
                    /* catch() { ... } // from try @ 00944488 with catch @ 009446d0 */
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar17 = *param_2;
      iVar7 = iVar17 + 4;
      *param_2 = iVar7;
      uVar8 = *(uint *)(param_1 + iVar7);
      *param_2 = iVar17 + 8;
      AvatarData::SetSkinColor(*(AvatarData **)(this + 0x68),uVar8);
                    /* catch() { ... } // from try @ 009444c4 with catch @ 00944718 */
      uVar12 = *(ushort *)(param_1 + *param_2);
                    /* catch() { ... } // from try @ 009444ec with catch @ 00944720 */
      *param_2 = *param_2 + 2;
      AvatarData::SetClothing(*(AvatarData **)(this + 0x68),4,(uint)uVar12);
      uVar12 = *(ushort *)(param_1 + *param_2);
      *param_2 = *param_2 + 2;
      AvatarData::SetClothing(*(AvatarData **)(this + 0x68),0,(uint)uVar12);
      uVar12 = *(ushort *)(param_1 + *param_2);
      *param_2 = *param_2 + 2;
      AvatarData::SetClothing(*(AvatarData **)(this + 0x68),7,(uint)uVar12);
      if (3 < *(ushort *)(param_4 + 8)) {
        iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),4);
        if (((iVar7 == 0x1650) && (uVar12 = *(ushort *)(param_4 + 8), 3 < uVar12)) ||
           ((iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),0), iVar7 == 0x1650 &&
            (uVar12 = *(ushort *)(param_4 + 8), 3 < uVar12)))) {
LAB_009447f0:
          uVar8 = *(uint *)(param_1 + *param_2);
          *param_2 = *param_2 + 4;
          lVar15 = *(long *)(this + 0x68);
          *(uint *)(lVar15 + 0x20) = *(uint *)(lVar15 + 0x20) | uVar8;
          uVar8 = *(uint *)(param_1 + *param_2);
          *param_2 = *param_2 + 4;
          *(uint *)(lVar15 + 0x24) = *(uint *)(lVar15 + 0x24) | uVar8;
        }
        else {
          iVar7 = AvatarData::GetClothing(*(AvatarData **)(this + 0x68),7);
          uVar12 = *(ushort *)(param_4 + 8);
          if ((iVar7 == 0x1650) && (3 < uVar12)) goto LAB_009447f0;
        }
        if (8 < uVar12) {
          uVar8 = *(uint *)(param_1 + *param_2);
          *param_2 = *param_2 + 4;
          AvatarData::SetRoleSkinType(*(AvatarData **)(this + 0x68),uVar8);
        }
      }
    }
    break;
  case (TileExtra)0x31:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(TileExtra *)(param_1 + (iVar7 + 4)) = this[9];
    }
    else {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      TVar11 = *(TileExtra *)(param_1 + (iVar7 + 4));
LAB_009441b4:
      this[9] = TVar11;
    }
    goto LAB_00944d5c;
  case (TileExtra)0x33:
    if (!param_5) {
      pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
      lVar15 = *(long *)pvVar25;
      iVar7 = *param_2;
      uVar18 = *(long *)(this + 0x58) - lVar15;
      if (param_3) {
        iVar17 = (int)(uVar18 >> 2);
        *(int *)(param_1 + iVar7) = iVar17;
        *param_2 = *param_2 + 4;
      }
      else {
        iVar17 = *(int *)(param_1 + iVar7);
        uVar18 = (long)uVar18 >> 2;
        *param_2 = iVar7 + 4;
        uVar21 = (ulong)iVar17;
        if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
          if (uVar21 < uVar18) {
            *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
          }
        }
        else {
          std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
        }
      }
      if (0 < iVar17) {
        MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar17 << 2,param_2,param_3);
      }
    }
    break;
  case (TileExtra)0x34:
    if (!param_5) {
      if (param_3) {
        *(TileExtra *)(param_1 + *param_2) = this[9];
        iVar7 = *param_2;
                    /* try { // try from 0094330c to 00a4333b has its CatchHandler @ 00943350 */
        *param_2 = iVar7 + 1;
        *(TileExtra *)(param_1 + (iVar7 + 1)) = this[0x30];
        iVar7 = *param_2;
        *param_2 = iVar7 + 1;
        *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0x34);
        TVar11 = this[0x30];
      }
      else {
        this[9] = *(TileExtra *)(param_1 + *param_2);
        iVar7 = *param_2;
        *param_2 = iVar7 + 1;
        TVar11 = *(TileExtra *)(param_1 + (iVar7 + 1));
        this[0x30] = TVar11;
        iVar7 = *param_2;
                    /* try { // try from 00944c08 to 00a44c0f has its CatchHandler @ 00944c14 */
        *param_2 = iVar7 + 1;
                    /* catch() { ... } // from try @ 00944c08 with catch @ 00944c14 */
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 1));
      }
      pTVar14 = this + 0x34;
      *param_2 = *param_2 + 4;
      if ((byte)TVar11 < 2) {
        TVar11 = (TileExtra)0x2;
LAB_00944c40:
        this[0x30] = TVar11;
      }
      else if (0x14 < (byte)TVar11) {
        TVar11 = (TileExtra)0x14;
        goto LAB_00944c40;
      }
                    /* try { // try from 00944c44 to 00a44c4f has its CatchHandler @ 00944d40 */
      if (*(int *)pTVar14 < 10) {
                    /* try { // try from 00944c50 to 00a44caf has its CatchHandler @ 00944ba0 */
        *(int *)pTVar14 = 10;
      }
      else if (0xfa < *(int *)pTVar14) {
        *(int *)pTVar14 = 0xfa;
      }
    }
    break;
  case (TileExtra)0x35:
    if (param_5) {
      if (!param_3) {
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
                    /* catch() { ... } // from try @ 00944cf0 with catch @ 00944d70 */
        iVar7 = *param_2 + 4;
        goto LAB_00944d78;
      }
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
      iVar7 = *param_2 + 4;
      goto LAB_009438c8;
    }
    break;
  case (TileExtra)0x36:
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    *(undefined4 *)(this + 0x28) = 0;
    break;
  case (TileExtra)0x37:
                    /* try { // try from 009431ec to 00a43203 has its CatchHandler @ 009432b0 */
    if (param_5) {
      if (param_3) {
        *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
      }
      else {
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      }
      iVar17 = *param_2;
      iVar7 = iVar17 + 4;
      *param_2 = iVar7;
      pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
      lVar15 = *(long *)pvVar25;
      uVar18 = *(long *)(this + 0x58) - lVar15;
      if (param_3) {
        iVar23 = (int)(uVar18 >> 2);
        *(int *)(param_1 + iVar7) = iVar23;
        *param_2 = *param_2 + 4;
      }
      else {
        iVar23 = *(int *)(param_1 + iVar7);
        uVar18 = (long)uVar18 >> 2;
        *param_2 = iVar17 + 8;
        uVar21 = (ulong)iVar23;
                    /* try { // try from 00944ba0 to 00a44c07 has its CatchHandler @ 00944ba0
                       catch() { ... } // from try @ 00944ba0 with catch @ 00944ba0
                       catch() { ... } // from try @ 00944c50 with catch @ 00944ba0
                       catch() { ... } // from try @ 00944cb8 with catch @ 00944ba0
                       catch() { ... } // from try @ 00944cfc with catch @ 00944ba0 */
        if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
          if (uVar21 < uVar18) {
            *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
          }
        }
        else {
          std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
        }
      }
      if (0 < iVar23) {
        MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar23 << 2,param_2,param_3);
      }
      goto switchD_009430bc_caseD_f;
    }
    break;
  case (TileExtra)0x38:
    MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    goto switchD_009430bc_caseD_28;
  case (TileExtra)0x3a:
    if (!param_5) {
      if (param_3) {
        *(TileExtra *)(param_1 + *param_2) = this[0x30];
        iVar7 = *param_2;
        *param_2 = iVar7 + 1;
        *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0x34);
      }
      else {
        this[0x30] = *(TileExtra *)(param_1 + *param_2);
        iVar7 = *param_2;
        *param_2 = iVar7 + 1;
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 1));
      }
      *param_2 = *param_2 + 4;
      MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    }
    break;
  case (TileExtra)0x3b:
    if (!param_5) {
      MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
      MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
      goto switchD_009430bc_caseD_42;
    }
    break;
  case (TileExtra)0x3c:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(TileExtra *)(param_1 + (iVar7 + 4)) = this[0x38];
    }
    else {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      this[0x38] = *(TileExtra *)(param_1 + (iVar7 + 4));
    }
    goto LAB_00944d5c;
  case (TileExtra)0x3d:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(*(long *)(this + 0x80) + 0xc);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 0xc) = *(undefined4 *)(param_1 + *param_2);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x80) + 0x10);
                    /* try { // try from 009443fc to 00a44413 has its CatchHandler @ 00944678 */
    }
    else {
      *(uchar *)(*(long *)(this + 0x80) + 0x10) = param_1[iVar7];
    }
    iVar7 = *param_2 + 1;
    *param_2 = iVar7;
    if (param_3) {
                    /* try { // try from 00944424 to 00a4442f has its CatchHandler @ 00944680 */
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x80) + 0x11);
    }
    else {
      *(uchar *)(*(long *)(this + 0x80) + 0x11) = param_1[iVar7];
    }
    iVar7 = *param_2 + 1;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 8);
    }
    else {
                    /* try { // try from 00944458 to 00a4445f has its CatchHandler @ 00944574 */
      *(undefined4 *)(*(long *)(this + 0x80) + 8) = *(undefined4 *)(param_1 + iVar7);
    }
                    /* try { // try from 00944460 to 00a44477 has its CatchHandler @ 009446c8 */
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = **(undefined4 **)(this + 0x80);
    }
    else {
                    /* try { // try from 00944488 to 00a44493 has its CatchHandler @ 009446d0 */
      **(undefined4 **)(this + 0x80) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 4);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 4) = *(undefined4 *)(param_1 + iVar7);
    }
                    /* try { // try from 009444bc to 00a444c3 has its CatchHandler @ 00944574 */
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
                    /* try { // try from 009444c4 to 00a444db has its CatchHandler @ 00944718 */
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 0x14);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 0x14) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
                    /* try { // try from 009444ec to 00a444f7 has its CatchHandler @ 00944720 */
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 0x18);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 0x18) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
                    /* try { // try from 0094451c to 00a4451f has its CatchHandler @ 00944574 */
                    /* try { // try from 00944520 to 00a449bf has its CatchHandler @ 00943f24 */
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 0x1c);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 0x1c) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x80) + 0x20);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x80) + 0x20) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
                    /* catch() { ... } // from try @ 00944280 with catch @ 00944574
                       catch() { ... } // from try @ 00944388 with catch @ 00944574
                       catch() { ... } // from try @ 00944458 with catch @ 00944574
                       catch() { ... } // from try @ 009444bc with catch @ 00944574
                       catch() { ... } // from try @ 0094451c with catch @ 00944574 */
                    /* catch() { ... } // from try @ 009442e0 with catch @ 0094457c */
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x80) + 0x24);
    }
    else {
      *(uchar *)(*(long *)(this + 0x80) + 0x24) = param_1[iVar7];
    }
    goto LAB_00944d5c;
  case (TileExtra)0x3e:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = **(undefined4 **)(this + 0x88);
    }
    else {
      **(undefined4 **)(this + 0x88) = *(undefined4 *)(param_1 + *param_2);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
                    /* try { // try from 009442e0 to 00a442f7 has its CatchHandler @ 0094457c */
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x88) + 4);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x88) + 4) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x88) + 8);
    }
    else {
      *(uchar *)(*(long *)(this + 0x88) + 8) = param_1[iVar7];
    }
    iVar7 = *param_2 + 1;
                    /* try { // try from 0094432c to 00a44343 has its CatchHandler @ 00944628 */
    *param_2 = iVar7;
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x88) + 9);
    }
    else {
      *(uchar *)(*(long *)(this + 0x88) + 9) = param_1[iVar7];
    }
                    /* try { // try from 00944354 to 00a4435f has its CatchHandler @ 00944630 */
    *param_2 = *param_2 + 1;
    if (param_5) {
      if (**(int **)(this + 0x88) == 0) {
        uVar6 = 0;
        *(undefined4 *)(this + 0x34) = 0;
      }
      else {
        uVar6 = GetMaxSuckerItemCount(**(int **)(this + 0x88));
        *(undefined4 *)(this + 0x34) = uVar6;
      }
                    /* catch() { ... } // from try @ 00944f1c with catch @ 009450a8 */
      if (param_3) {
        *(undefined4 *)(param_1 + *param_2) = uVar6;
      }
      else {
        *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
      }
      goto LAB_00945398;
    }
    break;
  case (TileExtra)0x3f:
    this_01 = (vector<CommandData,std::allocator<CommandData>> *)(this + 0x90);
    lVar13 = *(long *)this_01;
    iVar7 = *param_2;
    plVar24 = *(long **)(this + 0x98);
    lVar15 = (long)plVar24 - lVar13 >> 3;
    uVar18 = lVar15 * -0x5555555555555555;
    if (param_3) {
      iVar17 = (int)uVar18;
      *(int *)(param_1 + iVar7) = iVar17;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar17 = *(int *)(param_1 + iVar7);
      *param_2 = iVar7 + 4;
      uVar20 = (ulong)iVar17;
      uVar21 = uVar20 + lVar15 * 0x5555555555555555;
      if (uVar20 < uVar18 || uVar21 == 0) {
        if (uVar20 < uVar18) {
          plVar22 = (long *)(lVar13 + uVar20 * 0x18);
          for (plVar1 = plVar22; plVar24 != plVar1; plVar1 = plVar1 + 3) {
            puVar10 = (undefined8 *)(*plVar1 + -0x18);
            if (puVar10 != &DAT_016128d0) {
              piVar16 = (int *)(*plVar1 + -8);
              do {
                iVar7 = *piVar16;
                cVar3 = '\x01';
                bVar4 = (bool)ExclusiveMonitorPass(piVar16,0x10);
                if (bVar4) {
                  *piVar16 = iVar7 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar7 < 1) {
                operator_delete(puVar10);
              }
            }
          }
          *(long **)(this + 0x98) = plVar22;
        }
      }
      else {
        std::vector<CommandData,std::allocator<CommandData>>::_M_default_append(this_01,uVar21);
      }
    }
    if (0 < iVar17) {
      lVar15 = 0;
      lVar13 = 0;
      do {
        if (param_3) {
          *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(*(long *)this_01 + lVar15 + 0x10);
        }
        else {
          *(undefined4 *)(*(long *)this_01 + lVar15 + 0x10) = *(undefined4 *)(param_1 + *param_2);
        }
        iVar7 = *param_2 + 4;
        *param_2 = iVar7;
        if (param_3) {
          param_1[iVar7] = *(uchar *)(*(long *)this_01 + lVar15 + 0x14);
        }
        else {
          *(uchar *)(*(long *)this_01 + lVar15 + 0x14) = param_1[iVar7];
        }
        iVar7 = *param_2 + 1;
        *param_2 = iVar7;
        if (param_3) {
          *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)this_01 + lVar15 + 8);
        }
        else {
          *(undefined4 *)(*(long *)this_01 + lVar15 + 8) = *(undefined4 *)(param_1 + iVar7);
        }
        iVar7 = *param_2 + 4;
        *param_2 = iVar7;
        if (param_3) {
          *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)this_01 + lVar15 + 0xc);
        }
        else {
          *(undefined4 *)(*(long *)this_01 + lVar15 + 0xc) = *(undefined4 *)(param_1 + iVar7);
        }
        *param_2 = *param_2 + 4;
        MemorySerialize((string *)(*(long *)this_01 + lVar15),param_1,param_2,param_3);
        lVar13 = lVar13 + 1;
        lVar15 = lVar15 + 0x18;
      } while (lVar13 < iVar17);
    }
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x28);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
      lVar13 = ___stack_chk_guard;
    }
    else {
      *(undefined4 *)(this + 0x28) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
      lVar13 = ___stack_chk_guard;
    }
    goto LAB_00945398;
  case (TileExtra)0x40:
    MemorySerialize((string *)(this + 0x18),param_1,param_2,param_3);
    break;
  case (TileExtra)0x42:
switchD_009430bc_caseD_42:
    if (!param_3) {
      TVar11 = *(TileExtra *)(param_1 + *param_2);
      goto LAB_009441b4;
    }
    *(TileExtra *)(param_1 + *param_2) = this[9];
LAB_00944d5c:
    iVar7 = *param_2 + 1;
    goto LAB_009453a0;
  case (TileExtra)0x43:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    }
    else {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
    }
    iVar17 = *param_2;
    iVar7 = iVar17 + 4;
    *param_2 = iVar7;
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar23 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar23;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar23 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar17 + 8;
      uVar21 = (ulong)iVar23;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar23) {
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar23 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x44:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
    }
    else {
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 4;
    MemorySerialize((string *)(this + 0x20),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
    pvVar25 = (vector<int,std::allocator<int>> *)(this + 0x50);
    lVar15 = *(long *)pvVar25;
    iVar7 = *param_2;
    uVar18 = *(long *)(this + 0x58) - lVar15;
    if (param_3) {
      iVar17 = (int)(uVar18 >> 2);
      *(int *)(param_1 + iVar7) = iVar17;
      *param_2 = *param_2 + 4;
    }
    else {
      iVar17 = *(int *)(param_1 + iVar7);
      uVar18 = (long)uVar18 >> 2;
      *param_2 = iVar7 + 4;
      uVar21 = (ulong)iVar17;
      if (uVar21 < uVar18 || uVar21 - uVar18 == 0) {
        if (uVar21 < uVar18) {
          *(ulong *)(this + 0x58) = lVar15 + uVar21 * 4;
        }
      }
      else {
        std::vector<int,std::allocator<int>>::_M_default_append(pvVar25,uVar21 - uVar18);
      }
    }
    if (0 < iVar17) {
      MemorySerializeRaw(*(uchar **)pvVar25,param_1,iVar17 << 2,param_2,param_3);
    }
    break;
  case (TileExtra)0x45:
  case (TileExtra)0x46:
    if (param_3) {
                    /* try { // try from 0094311c to 00a4312b has its CatchHandler @ 0094319c */
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xd8);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xdc);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
    }
    else {
      *(undefined4 *)(this + 0xd8) = *(undefined4 *)(param_1 + *param_2);
                    /* catch() { ... } // from try @ 0094306c with catch @ 00943194 */
      iVar7 = *param_2;
                    /* catch() { ... } // from try @ 00943158 with catch @ 00943198 */
                    /* catch() { ... } // from try @ 0094311c with catch @ 0094319c */
      *param_2 = iVar7 + 4;
                    /* try { // try from 009431a0 to 00a431eb has its CatchHandler @ 009431a0
                       catch() { ... } // from try @ 009431a0 with catch @ 009431a0
                       catch() { ... } // from try @ 0094333c with catch @ 009431a0 */
      *(undefined4 *)(this + 0xdc) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (7 < *(ushort *)(param_4 + 8)) {
      if (param_3) {
        *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0xe4);
      }
      else {
        *(undefined4 *)(this + 0xe4) = *(undefined4 *)(param_1 + iVar7);
      }
      goto LAB_00945398;
    }
    break;
  case (TileExtra)0x47:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xd8);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xdc);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0x34);
    }
    else {
      *(undefined4 *)(this + 0xd8) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xdc) = *(undefined4 *)(param_1 + (iVar7 + 4));
                    /* try { // try from 00944280 to 00a442df has its CatchHandler @ 00944574 */
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + (iVar7 + 4));
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (7 < *(ushort *)(param_4 + 8)) {
      if (param_3) {
        *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0xe4);
      }
      else {
        *(undefined4 *)(this + 0xe4) = *(undefined4 *)(param_1 + iVar7);
      }
      iVar7 = *param_2 + 4;
      *param_2 = iVar7;
    }
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = **(undefined4 **)(this + 0x88);
    }
    else {
      **(undefined4 **)(this + 0x88) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(*(long *)(this + 0x88) + 4);
    }
    else {
      *(undefined4 *)(*(long *)(this + 0x88) + 4) = *(undefined4 *)(param_1 + iVar7);
    }
    iVar7 = *param_2 + 4;
    *param_2 = iVar7;
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x88) + 8);
    }
    else {
      *(uchar *)(*(long *)(this + 0x88) + 8) = param_1[iVar7];
    }
    iVar7 = *param_2 + 1;
    *param_2 = iVar7;
    if (param_3) {
      param_1[iVar7] = *(uchar *)(*(long *)(this + 0x88) + 9);
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(param_1 + (iVar7 + 1)) = *(undefined4 *)(this + 0xc);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xe0);
                    /* try { // try from 00944f1c to 00a44f27 has its CatchHandler @ 009450a8 */
    }
    else {
      *(uchar *)(*(long *)(this + 0x88) + 9) = param_1[iVar7];
                    /* try { // try from 00944f28 to 00a4501b has its CatchHandler @ 00944da4 */
      iVar7 = *param_2;
      *param_2 = iVar7 + 1;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar7 + 1));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xe0) = *(undefined4 *)(param_1 + (iVar7 + 4));
    }
    goto LAB_00945398;
  case (TileExtra)0x48:
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xe8);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xec);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xf0);
    }
    else {
      *(undefined4 *)(this + 0xe8) = *(undefined4 *)(param_1 + *param_2);
      iVar7 = *param_2;
                    /* try { // try from 00944388 to 00a44393 has its CatchHandler @ 00944574 */
      *param_2 = iVar7 + 4;
                    /* try { // try from 00944394 to 00a443ab has its CatchHandler @ 009445d0 */
      *(undefined4 *)(this + 0xec) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xf0) = *(undefined4 *)(param_1 + (iVar7 + 4));
    }
LAB_00945398:
    iVar7 = *param_2 + 4;
LAB_009453a0:
    *param_2 = iVar7;
  }
  this_00 = (ItemInfoManager *)GetItemInfoManager();
  uVar8 = Tile::GetItemID(param_6);
  piVar16 = (int *)ItemInfoManager::GetItemByIDSafe(this_00,uVar8 & 0xffff);
  if (piVar16 == (int *)0x0) goto LAB_00945628;
  if ((*(byte *)((long)piVar16 + 0x45) >> 1 & 1) == 0) {
    if ((*piVar16 == 0x1992) && (4 < *(ushort *)(param_4 + 8))) {
      if (param_3) {
        *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xb8);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc0);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xbc);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xcc);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xc4);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 200);
      }
      else {
        *(undefined4 *)(this + 0xb8) = *(undefined4 *)(param_1 + *param_2);
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0xc0) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0xbc) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0xcc) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 0xc4) = *(undefined4 *)(param_1 + (iVar7 + 4));
        iVar7 = *param_2;
        *param_2 = iVar7 + 4;
        *(undefined4 *)(this + 200) = *(undefined4 *)(param_1 + (iVar7 + 4));
      }
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      if ((*(ushort *)(param_4 + 8) < 0xb) || (param_5)) goto LAB_00945628;
      lVar15 = (long)(iVar7 + 4);
      if (param_3) goto LAB_00945608;
LAB_00945614:
      *(undefined8 *)(this + 0xf8) = *(undefined8 *)(param_1 + lVar15);
    }
    else {
      if ((this[8] != (TileExtra)0x2a) || ((*(ushort *)(param_4 + 8) < 0xb || (param_5))))
      goto LAB_00945628;
      lVar15 = (long)*param_2;
      if (!param_3) goto LAB_00945614;
LAB_00945608:
      *(undefined8 *)(param_1 + lVar15) = *(undefined8 *)(this + 0xf8);
    }
    iVar7 = *param_2 + 8;
  }
  else {
    if (*piVar16 == 0x16b6) {
      iVar7 = *param_2;
    }
    else {
      if (param_3) {
        *(TileExtra *)(param_1 + *param_2) = this[9];
      }
      else {
        this[9] = *(TileExtra *)(param_1 + *param_2);
      }
      iVar7 = *param_2 + 1;
      *param_2 = iVar7;
    }
    if (param_3) {
      *(undefined4 *)(param_1 + iVar7) = *(undefined4 *)(this + 0xa8);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xac);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xb0);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(param_1 + (iVar7 + 4)) = *(undefined4 *)(this + 0xb4);
    }
    else {
      *(undefined4 *)(this + 0xa8) = *(undefined4 *)(param_1 + iVar7);
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xac) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xb0) = *(undefined4 *)(param_1 + (iVar7 + 4));
      iVar7 = *param_2;
      *param_2 = iVar7 + 4;
      *(undefined4 *)(this + 0xb4) = *(undefined4 *)(param_1 + (iVar7 + 4));
    }
LAB_00945564:
    iVar7 = *param_2 + 4;
  }
  *param_2 = iVar7;
LAB_00945628:
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar16 = (int *)(local_a8 + -8);
    do {
      iVar7 = *piVar16;
      cVar3 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar16,0x10);
      if (bVar4) {
        *piVar16 = iVar7 + -1;
        cVar3 = ExclusiveMonitorsStatus();
      }
    } while (cVar3 != '\0');
    if (iVar7 < 1) {
      operator_delete(local_a8 + -0x18);
    }
  }
  if (lVar13 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
switchD_009430bc_caseD_28:
  if (param_3) {
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x34);
                    /* catch() { ... } // from try @ 00944520 with catch @ 00943f24 */
  }
  else {
    *(undefined4 *)(this + 0x34) = *(undefined4 *)(param_1 + *param_2);
  }
  goto LAB_00945398;
}


