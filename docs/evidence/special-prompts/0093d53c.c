/* WARNING: Removing unreachable block (ram,0x0093da44) */
/* WARNING: Removing unreachable block (ram,0x0093d998) */
/* WARNING: Removing unreachable block (ram,0x0093d958) */
/* WARNING: Removing unreachable block (ram,0x0093d978) */
/* WARNING: Removing unreachable block (ram,0x0093da24) */
/* WARNING: Removing unreachable block (ram,0x0093da64) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetRootString(int, World*) */

void Tile::GetRootString(int param_1,World *param_2)

{
  int iVar1;
  ushort uVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  Tile *pTVar6;
  long lVar7;
  WorldRenderer *pWVar8;
  ulong uVar9;
  ItemInfoManager *pIVar10;
  long *plVar11;
  TileExtra *this;
  long in_x2;
  uint uVar12;
  undefined8 *in_x8;
  int *piVar13;
  long local_90;
  long local_88;
  long local_80;
  long local_78;
  long local_70;
  long local_68;
  long local_58;

  lVar5 = ___stack_chk_guard;
  pTVar6 = (Tile *)(ulong)(uint)param_1;
  local_58 = ___stack_chk_guard;
  *in_x8 = &DAT_016128e8;
  lVar7 = GetWorldRenderer();
  if (lVar7 == 0) {
LAB_0093d5a8:
    uVar12 = (uint)*(ushort *)(pTVar6 + 4);
  }
  else {
    pWVar8 = (WorldRenderer *)GetWorldRenderer();
    uVar9 = WorldRenderer::IsDisguised(pWVar8,pTVar6);
    if (((uVar9 & 1) == 0) || (*(short *)(pTVar6 + 4) != 0)) goto LAB_0093d5a8;
                    /* try { // try from 0093d83c to 00a3d83f has its CatchHandler @ 0093d848 */
    uVar12 = *(uint *)(pTVar6 + 0x74);
                    /* try { // try from 0093d840 to 00a3d84b has its CatchHandler @ 0093d76c */
  }
  uVar9 = IsShortRootBlock(uVar12 & 0xffff);
  if ((uVar9 & 1) == 0) {
    lVar7 = GetWorldRenderer();
    if (lVar7 == 0) {
LAB_0093d6c4:
      uVar12 = (uint)*(ushort *)(pTVar6 + 4);
    }
    else {
      pWVar8 = (WorldRenderer *)GetWorldRenderer();
      uVar9 = WorldRenderer::IsDisguised(pWVar8,pTVar6);
      if (((uVar9 & 1) == 0) || (*(short *)(pTVar6 + 4) != 0)) goto LAB_0093d6c4;
      uVar12 = *(uint *)(pTVar6 + 0x74);
    }
    uVar9 = IsMatureRootBlock(uVar12 & 0xffff);
    if ((uVar9 & 1) == 0) goto LAB_0093d930;
    pIVar10 = (ItemInfoManager *)GetItemInfoManager();
    lVar7 = GetWorldRenderer();
    if (lVar7 == 0) {
LAB_0093d6fc:
      uVar12 = (uint)*(ushort *)(pTVar6 + 4);
    }
    else {
      pWVar8 = (WorldRenderer *)GetWorldRenderer();
      uVar9 = WorldRenderer::IsDisguised(pWVar8,pTVar6);
      if (((uVar9 & 1) == 0) || (*(short *)(pTVar6 + 4) != 0)) goto LAB_0093d6fc;
      uVar12 = *(uint *)(pTVar6 + 0x74);
    }
    lVar7 = ItemInfoManager::GetItemByIDSafe(pIVar10,uVar12 & 0xffff);
    if (lVar7 != 0) {
      ItemInfo::GetBaseName(SUB81(lVar7,0));
      plVar11 = (long *)FUN_010f03d0(&local_90,0,&DAT_0111e1d0,2);
      local_88 = *plVar11;
      *plVar11 = (long)&DAT_016128e8;
      plVar11 = (long *)FUN_010ee814(&local_88,"``",2);
      local_80 = *plVar11;
      *plVar11 = (long)&DAT_016128e8;
                    /* try { // try from 0093d76c to 00a3d7c7 has its CatchHandler @ 0093d76c
                       catch() { ... } // from try @ 0093d76c with catch @ 0093d76c
                       catch() { ... } // from try @ 0093d7d8 with catch @ 0093d76c
                       catch() { ... } // from try @ 0093d834 with catch @ 0093d76c
                       catch() { ... } // from try @ 0093d840 with catch @ 0093d76c */
      FUN_010ee654();
      if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
        piVar13 = (int *)(local_80 + -8);
        do {
          iVar1 = *piVar13;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
          if (bVar4) {
            *piVar13 = iVar1 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_80 + -0x18));
        }
      }
      if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
        piVar13 = (int *)(local_88 + -8);
        do {
          iVar1 = *piVar13;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
          if (bVar4) {
            *piVar13 = iVar1 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_88 + -0x18));
        }
      }
      if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
        piVar13 = (int *)(local_90 + -8);
        do {
          iVar1 = *piVar13;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
          if (bVar4) {
            *piVar13 = iVar1 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_90 + -0x18));
        }
      }
    }
    this = *(TileExtra **)(pTVar6 + 0x28);
    if ((this == (TileExtra *)0x0) || (this[8] != (TileExtra)0x3)) {
      uVar2 = *(ushort *)(pTVar6 + 0x5c);
      if ((uVar2 != 0) || (*(long *)(in_x2 + 0x108) != 0)) {
        if (this != (TileExtra *)0x0) {
                    /* try { // try from 0093d7c8 to 00a3d7d7 has its CatchHandler @ 0093d820 */
          if (this[8] == (TileExtra)0x3) goto LAB_0093d90c;
          uVar2 = *(ushort *)(pTVar6 + 0x5c);
        }
        uVar9 = (ulong)uVar2;
                    /* try { // try from 0093d7d8 to 00a3d82f has its CatchHandler @ 0093d76c */
        if (uVar2 == 0) {
          if (*(long *)(in_x2 + 0x108) == 0) {
            uVar9 = 0;
          }
          else {
            uVar9 = (ulong)*(ushort *)(*(long *)(in_x2 + 0x108) + 0xc);
          }
        }
        pTVar6 = (Tile *)(*(long *)(in_x2 + 0x28) + uVar9 * 0x80);
        if (pTVar6 == (Tile *)0x0) goto LAB_0093d930;
        this = *(TileExtra **)(pTVar6 + 0x28);
        goto LAB_0093d90c;
      }
    }
    else {
LAB_0093d90c:
      uVar9 = TileExtra::HasKeyToLock(this,(int)param_2,pTVar6);
      if ((uVar9 & 1) == 0) goto LAB_0093d930;
    }
    FUN_010ee814();
    goto LAB_0093d930;
  }
  pIVar10 = (ItemInfoManager *)GetItemInfoManager();
  lVar7 = GetWorldRenderer();
  if (lVar7 == 0) {
LAB_0093d5e0:
    uVar12 = (uint)*(ushort *)(pTVar6 + 4);
  }
  else {
    pWVar8 = (WorldRenderer *)GetWorldRenderer();
    uVar9 = WorldRenderer::IsDisguised(pWVar8,pTVar6);
    if (((uVar9 & 1) == 0) || (*(short *)(pTVar6 + 4) != 0)) goto LAB_0093d5e0;
    uVar12 = *(uint *)(pTVar6 + 0x74);
  }
  lVar7 = ItemInfoManager::GetItemByIDSafe(pIVar10,uVar12 & 0xffff);
  if (lVar7 != 0) {
    ItemInfo::GetBaseName(SUB81(lVar7,0));
    plVar11 = (long *)FUN_010f03d0(&local_78,0,&DAT_0111e1d0,2);
    local_70 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    plVar11 = (long *)FUN_010ee814(&local_70,"``",2);
    local_68 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    FUN_010ee654();
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093d870 with catch @ 0093d894
                        */
      piVar13 = (int *)(local_68 + -8);
      do {
        iVar1 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar1 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_68 + -0x18));
      }
    }
    if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0093d8b0 to 00a3d8b3 has its CatchHandler @ 0093d8b4 */
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093d8b0 with catch @ 0093d8b4
                        */
                    /* try { // try from 0093d8b8 to 00a3d8bb has its CatchHandler @ 0093d8c4 */
      piVar13 = (int *)(local_70 + -8);
                    /* try { // try from 0093d8bc to 00a3d8c7 has its CatchHandler @ 0093d84c */
      do {
        iVar1 = *piVar13;
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093d8b8 with catch @ 0093d8c4
                        */
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar1 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_70 + -0x18));
      }
    }
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_78 + -8);
      do {
        iVar1 = *piVar13;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar4) {
          *piVar13 = iVar1 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
  }
  uVar2 = *(ushort *)(pTVar6 + 8);
  if ((uVar2 >> 6 & 1) == 0) {
    FUN_010ee814();
  }
  else if ((uVar2 & 0x220) == 0x220) {
    FUN_010ee814();
  }
  else if ((uVar2 >> 5 & 1) == 0) {
                    /* catch() { ... } // from try @ 0093d7c8 with catch @ 0093d820 */
    if ((uVar2 & 0x200) == 0) {
                    /* try { // try from 0093d830 to 00a3d833 has its CatchHandler @ 0093d838 */
                    /* try { // try from 0093d834 to 00a3d83b has its CatchHandler @ 0093d76c */
      FUN_010ee814();
                    /* catch() { ... } // from try @ 0093d830 with catch @ 0093d838 */
    }
    else {
                    /* try { // try from 0093d870 to 00a3d877 has its CatchHandler @ 0093d894 */
                    /* try { // try from 0093d878 to 00a3d8af has its CatchHandler @ 0093d84c */
      FUN_010ee814();
    }
  }
  else {
                    /* catch() { ... } // from try @ 0093d83c with catch @ 0093d848 */
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093d878 with catch @ 0093d84c
                       catch(type#1 @ 00000000) { ... } // from try @ 0093d8bc with catch @ 0093d84c
                        */
    FUN_010ee814();
  }
LAB_0093d930:
  if (lVar5 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
