/* WARNING: Removing unreachable block (ram,0x0093d1b4) */
/* WARNING: Removing unreachable block (ram,0x0093d174) */
/* WARNING: Removing unreachable block (ram,0x0093d234) */
/* WARNING: Removing unreachable block (ram,0x0093d214) */
/* WARNING: Removing unreachable block (ram,0x0093d1f4) */
/* WARNING: Removing unreachable block (ram,0x0093d194) */
/* WARNING: Removing unreachable block (ram,0x0093d1d4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetTreeString(int, World*) */

void Tile::GetTreeString(int param_1,World *param_2)

{
  ushort uVar1;
  char cVar2;
  bool bVar3;
  uint uVar4;
  long lVar5;
  int iVar6;
  int iVar7;
  Tile *pTVar8;
  ItemInfoManager *pIVar9;
  long lVar10;
  long *plVar11;
  TileExtra *this;
  undefined8 *puVar12;
  long in_x2;
  undefined8 *in_x8;
  int *piVar13;
  ulong uVar14;
  long local_a0;
  long local_98;
  long local_90;
  long local_88;
  long local_80;
  long local_78;
  undefined1 *local_70 [3];
  long local_58;

  lVar5 = ___stack_chk_guard;
  pTVar8 = (Tile *)(ulong)(uint)param_1;
                    /* try { // try from 0093cde4 to 00a3cdef has its CatchHandler @ 0093ce84 */
                    /* try { // try from 0093cdf0 to 00a3cecf has its CatchHandler @ 0093cc5c */
  local_58 = ___stack_chk_guard;
  if (*(short *)(pTVar8 + 4) == 0) {
    FUN_010edbf8();
    goto LAB_0093d0bc;
  }
  pIVar9 = (ItemInfoManager *)GetItemInfoManager();
  iVar6 = ItemInfoManager::GetBaseItem(pIVar9,*(ushort *)(pTVar8 + 4) - 1);
  pIVar9 = (ItemInfoManager *)GetItemInfoManager();
  ItemInfoManager::GetItemByIDSafe(pIVar9,iVar6);
  pIVar9 = (ItemInfoManager *)GetItemInfoManager();
  lVar10 = ItemInfoManager::GetItemByIDSafe(pIVar9,iVar6 + 1);
  iVar6 = *(int *)(lVar10 + 0xa0);
  iVar7 = TileExtra::GetGrowth(*(TileExtra **)(pTVar8 + 0x28));
  uVar4 = iVar6 - iVar7;
  local_70[0] = &DAT_016128e8;
  if ((int)uVar4 < 1) {
    this = *(TileExtra **)(pTVar8 + 0x28);
    if ((this == (TileExtra *)0x0) || (this[8] != (TileExtra)0x3)) {
      uVar1 = *(ushort *)(pTVar8 + 0x5c);
                    /* try { // try from 0093cf60 to 00a3d007 has its CatchHandler @ 0093cf60
                       catch() { ... } // from try @ 0093cf60 with catch @ 0093cf60
                       catch() { ... } // from try @ 0093d014 with catch @ 0093cf60 */
      if ((uVar1 != 0) || (*(long *)(in_x2 + 0x108) != 0)) {
        if (this != (TileExtra *)0x0) {
          if (this[8] == (TileExtra)0x3) goto LAB_0093cfe8;
          uVar1 = *(ushort *)(pTVar8 + 0x5c);
        }
        uVar14 = (ulong)uVar1;
        if (uVar1 == 0) {
          if (*(long *)(in_x2 + 0x108) == 0) {
            uVar14 = 0;
          }
          else {
            uVar14 = (ulong)*(ushort *)(*(long *)(in_x2 + 0x108) + 0xc);
          }
        }
        pTVar8 = (Tile *)(*(long *)(in_x2 + 0x28) + uVar14 * 0x80);
        if (pTVar8 == (Tile *)0x0) goto LAB_0093d00c;
        this = *(TileExtra **)(pTVar8 + 0x28);
        goto LAB_0093cfe8;
      }
    }
    else {
LAB_0093cfe8:
      uVar14 = TileExtra::HasKeyToLock(this,(int)param_2,pTVar8);
      if ((uVar14 & 1) == 0) goto LAB_0093d00c;
    }
                    /* try { // try from 0093d008 to 00a3d013 has its CatchHandler @ 0093d1f4 */
    FUN_010ee814(local_70,"\n`w(Punch to harvest)``",0x17);
  }
  else {
    IntToTimeSeconds(uVar4,true,false);
                    /* catch() { ... } // from try @ 0093cde4 with catch @ 0093ce84 */
    plVar11 = (long *)FUN_010f03d0(&local_88,0,&DAT_0111e1be,3);
    local_80 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    plVar11 = (long *)FUN_010ee814(&local_80," to harvest``",0xd);
    local_78 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    FUN_010ee654(local_70,&local_78);
                    /* catch() { ... } // from try @ 0093cd28 with catch @ 0093cecc */
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_78 + -8);
      do {
        iVar6 = *piVar13;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar3) {
          *piVar13 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_80 + -8);
      do {
        iVar6 = *piVar13;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar3) {
          *piVar13 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_80 + -0x18));
      }
    }
    if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_88 + -8);
      do {
        iVar6 = *piVar13;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar3) {
          *piVar13 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_88 + -0x18));
      }
    }
  }
LAB_0093d00c:
                    /* try { // try from 0093d014 to 00a3d23b has its CatchHandler @ 0093cf60 */
  ItemInfo::GetTreeName();
  plVar11 = (long *)FUN_010f03d0(&local_a0,0,&DAT_0111e1d0,2);
  local_98 = *plVar11;
  *plVar11 = (long)&DAT_016128e8;
  plVar11 = (long *)FUN_010ee654(&local_98,local_70);
  local_90 = *plVar11;
  *plVar11 = (long)&DAT_016128e8;
  puVar12 = (undefined8 *)FUN_010ee814(&local_90,"``",2);
  *in_x8 = *puVar12;
  *puVar12 = &DAT_016128e8;
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_90 + -8);
    do {
      iVar6 = *piVar13;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar3) {
        *piVar13 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_98 + -8);
    do {
      iVar6 = *piVar13;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar3) {
        *piVar13 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_a0 + -8);
    do {
      iVar6 = *piVar13;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar3) {
        *piVar13 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  if ((undefined8 *)(local_70[0] + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_70[0] + -8);
    do {
      iVar6 = *piVar13;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar3) {
        *piVar13 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete(local_70[0] + -0x18);
    }
  }
LAB_0093d0bc:
  if (lVar5 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
