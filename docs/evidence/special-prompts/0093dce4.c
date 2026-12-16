/* WARNING: Removing unreachable block (ram,0x0093e104) */
/* WARNING: Removing unreachable block (ram,0x0093e1e4) */
/* WARNING: Removing unreachable block (ram,0x0093e184) */
/* WARNING: Removing unreachable block (ram,0x0093e144) */
/* WARNING: Removing unreachable block (ram,0x0093e164) */
/* WARNING: Removing unreachable block (ram,0x0093e1c4) */
/* WARNING: Removing unreachable block (ram,0x0093e1a4) */
/* WARNING: Removing unreachable block (ram,0x0093e124) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetGivingTreeString(int, World*) */

void Tile::GetGivingTreeString(int param_1,World *param_2)

{
  int iVar1;
  int iVar2;
  ushort uVar3;
  char cVar4;
  bool bVar5;
  uint uVar6;
  long lVar7;
  int iVar8;
  Tile *pTVar9;
  ItemInfoManager *this;
  long lVar10;
  long *plVar11;
  TileExtra *this_00;
  undefined8 *puVar12;
  long in_x2;
  undefined8 *in_x8;
  int *piVar13;
  ulong uVar14;
  long local_c0;
  long local_b8;
  long local_b0;
  long local_a8;
  long local_a0;
  long local_98;
  long local_90;
  undefined1 *local_88 [4];
  long local_68;

  lVar7 = ___stack_chk_guard;
  pTVar9 = (Tile *)(ulong)(uint)param_1;
                    /* catch() { ... } // from try @ 0093dc9c with catch @ 0093dcf4 */
                    /* try { // try from 0093dd04 to 00a3dd07 has its CatchHandler @ 0093dd0c */
                    /* try { // try from 0093dd08 to 00a3dd0f has its CatchHandler @ 0093dc40 */
                    /* catch() { ... } // from try @ 0093dd04 with catch @ 0093dd0c */
                    /* try { // try from 0093dd10 to 00a3dd13 has its CatchHandler @ 0093dd1c */
                    /* try { // try from 0093dd14 to 00a3dd1f has its CatchHandler @ 0093dc40 */
  local_68 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 0093dd10 with catch @ 0093dd1c */
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093dd4c with catch @ 0093dd20
                       catch(type#1 @ 00000000) { ... } // from try @ 0093dd90 with catch @ 0093dd20
                        */
  if (*(short *)(pTVar9 + 4) == 0) {
    FUN_010edbf8();
    goto LAB_0093e090;
  }
  if ((*(byte *)(*(long *)(pTVar9 + 0x28) + 9) & 1) != 0) {
    FUN_010edbf8();
    goto LAB_0093e090;
  }
  this = (ItemInfoManager *)GetItemInfoManager();
  lVar10 = ItemInfoManager::GetItemByIDSafe(this,(uint)*(ushort *)(pTVar9 + 4));
                    /* try { // try from 0093dd44 to 00a3dd4b has its CatchHandler @ 0093dd68 */
  iVar2 = *(int *)(lVar10 + 0xc4);
                    /* try { // try from 0093dd4c to 00a3dd83 has its CatchHandler @ 0093dd20 */
  iVar8 = TileExtra::GetGrowth(*(TileExtra **)(pTVar9 + 0x28));
  local_88[0] = &DAT_016128e8;
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093dd44 with catch @ 0093dd68
                        */
  if (*(byte *)(*(long *)(pTVar9 + 0x28) + 0x30) != 0) {
    toString<int>((uint)*(byte *)(*(long *)(pTVar9 + 0x28) + 0x30));
                    /* try { // try from 0093dd84 to 00a3dd87 has its CatchHandler @ 0093dd88 */
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093dd84 with catch @ 0093dd88
                        */
                    /* try { // try from 0093dd8c to 00a3dd8f has its CatchHandler @ 0093dd98 */
                    /* try { // try from 0093dd90 to 00a3dd9b has its CatchHandler @ 0093dd20 */
    plVar11 = (long *)FUN_010f03d0(&local_a0,0,"\n",1);
    local_98 = *plVar11;
                    /* catch(type#1 @ 00000000) { ... } // from try @ 0093dd8c with catch @ 0093dd98
                        */
    *plVar11 = (long)&DAT_016128e8;
    plVar11 = (long *)FUN_010ee814(&local_98,"% Decorated",0xb);
    local_90 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    FUN_010ee654(local_88,&local_90);
    if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_90 + -8);
      do {
        iVar1 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar1 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_90 + -0x18));
      }
    }
    if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_98 + -8);
      do {
        iVar1 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar1 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_98 + -0x18));
      }
    }
    if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_a0 + -8);
      do {
        iVar1 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar1 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_a0 + -0x18));
      }
    }
  }
  uVar6 = iVar2 - iVar8;
  if ((int)uVar6 < 1) {
    this_00 = *(TileExtra **)(pTVar9 + 0x28);
    if ((this_00 == (TileExtra *)0x0) || (this_00[8] != (TileExtra)0x3)) {
      uVar3 = *(ushort *)(pTVar9 + 0x5c);
      if ((uVar3 != 0) || (*(long *)(in_x2 + 0x108) != 0)) {
        if (this_00 != (TileExtra *)0x0) {
          if (this_00[8] == (TileExtra)0x3) goto LAB_0093e014;
          uVar3 = *(ushort *)(pTVar9 + 0x5c);
        }
        uVar14 = (ulong)uVar3;
        if (uVar3 == 0) {
          if (*(long *)(in_x2 + 0x108) == 0) {
            uVar14 = 0;
          }
          else {
            uVar14 = (ulong)*(ushort *)(*(long *)(in_x2 + 0x108) + 0xc);
          }
        }
        pTVar9 = (Tile *)(*(long *)(in_x2 + 0x28) + uVar14 * 0x80);
        if (pTVar9 == (Tile *)0x0) goto LAB_0093e038;
                    /* try { // try from 0093e010 to 00a3e06f has its CatchHandler @ 0093e010
                       catch() { ... } // from try @ 0093e010 with catch @ 0093e010
                       catch() { ... } // from try @ 0093e07c with catch @ 0093e010 */
        this_00 = *(TileExtra **)(pTVar9 + 0x28);
        goto LAB_0093e014;
      }
    }
    else {
LAB_0093e014:
      uVar14 = TileExtra::HasKeyToLock(this_00,(int)param_2,pTVar9);
      if ((uVar14 & 1) == 0) goto LAB_0093e038;
    }
    FUN_010ee814(local_88,&DAT_0111e240,0x1b);
  }
  else {
    IntToTimeSeconds(uVar6,true,false);
    plVar11 = (long *)FUN_010f03d0(&local_b8,0,"\n",1);
    local_b0 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    plVar11 = (long *)FUN_010ee814(&local_b0," to gift!",9);
    local_a8 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
    FUN_010ee654(local_88,&local_a8);
    if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_a8 + -8);
      do {
        iVar2 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar2 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_a8 + -0x18));
      }
    }
    if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_b0 + -8);
      do {
        iVar2 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar2 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_b0 + -0x18));
      }
    }
    if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
      piVar13 = (int *)(local_b8 + -8);
      do {
        iVar2 = *piVar13;
        cVar4 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
        if (bVar5) {
          *piVar13 = iVar2 + -1;
          cVar4 = ExclusiveMonitorsStatus();
        }
      } while (cVar4 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_b8 + -0x18));
      }
    }
  }
LAB_0093e038:
  FUN_00835f14(&local_c0,"`7Giving Tree",local_88);
  puVar12 = (undefined8 *)FUN_010ee814(&local_c0,"``",2);
  *in_x8 = *puVar12;
  *puVar12 = &DAT_016128e8;
                    /* try { // try from 0093e070 to 00a3e07b has its CatchHandler @ 0093e0a4 */
                    /* try { // try from 0093e07c to 00a3e0c3 has its CatchHandler @ 0093e010 */
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_c0 + -8);
    do {
      iVar2 = *piVar13;
      cVar4 = '\x01';
      bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar5) {
        *piVar13 = iVar2 + -1;
        cVar4 = ExclusiveMonitorsStatus();
      }
    } while (cVar4 != '\0');
    if (iVar2 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
  if ((undefined8 *)(local_88[0] + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_88[0] + -8);
    do {
      iVar2 = *piVar13;
      cVar4 = '\x01';
      bVar5 = (bool)ExclusiveMonitorPass(piVar13,0x10);
      if (bVar5) {
        *piVar13 = iVar2 + -1;
        cVar4 = ExclusiveMonitorsStatus();
      }
    } while (cVar4 != '\0');
    if (iVar2 < 1) {
      operator_delete(local_88[0] + -0x18);
    }
  }
LAB_0093e090:
  if (lVar7 != local_68) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 0093e070 with catch @ 0093e0a4 */
  return;
}
