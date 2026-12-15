/* WARNING: Removing unreachable block (ram,0x00940500) */
/* WARNING: Removing unreachable block (ram,0x009404c0) */
/* WARNING: Removing unreachable block (ram,0x00940560) */
/* WARNING: Removing unreachable block (ram,0x00940540) */
/* WARNING: Removing unreachable block (ram,0x009404e0) */
/* WARNING: Removing unreachable block (ram,0x00940520) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetProviderString(int, World*) */

void Tile::GetProviderString(int param_1,World *param_2)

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
  long local_98;
  long local_90;
  long local_88;
  long local_80;
  long local_78;
  undefined1 *local_70 [3];
  long local_58;

  lVar5 = ___stack_chk_guard;
  pTVar8 = (Tile *)(ulong)(uint)param_1;
  local_58 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00940058 with catch @ 009401b0 */
                    /* catch() { ... } // from try @ 009400a4 with catch @ 009401b8 */
  if (*(short *)(pTVar8 + 4) == 0) {
                    /* catch() { ... } // from try @ 009400e8 with catch @ 00940290 */
                    /* catch() { ... } // from try @ 00940140 with catch @ 00940294 */
                    /* catch() { ... } // from try @ 0094023c with catch @ 00940298 */
                    /* catch() { ... } // from try @ 009401e4 with catch @ 0094029c */
    FUN_010edbf8();
                    /* catch() { ... } // from try @ 0094048c with catch @ 009402a0 */
    goto LAB_00940408;
  }
  pIVar9 = (ItemInfoManager *)GetItemInfoManager();
  iVar6 = ItemInfoManager::GetBaseItem(pIVar9,(uint)*(ushort *)(pTVar8 + 4));
  pIVar9 = (ItemInfoManager *)GetItemInfoManager();
  lVar10 = ItemInfoManager::GetItemByIDSafe(pIVar9,iVar6);
  iVar6 = *(int *)(lVar10 + 0xa0);
                    /* try { // try from 009401e4 to 00a40213 has its CatchHandler @ 0094029c */
  iVar7 = TileExtra::GetGrowth(*(TileExtra **)(pTVar8 + 0x28));
  uVar4 = iVar6 - iVar7;
  local_70[0] = &DAT_016128e8;
  if ((int)uVar4 < 1) {
    this = *(TileExtra **)(pTVar8 + 0x28);
    if ((this == (TileExtra *)0x0) || (this[8] != (TileExtra)0x3)) {
      uVar1 = *(ushort *)(pTVar8 + 0x5c);
      if ((uVar1 != 0) || (*(long *)(in_x2 + 0x108) != 0)) {
        if (this != (TileExtra *)0x0) {
          if (this[8] == (TileExtra)0x3) goto LAB_00940330;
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
        if (pTVar8 == (Tile *)0x0) goto LAB_00940354;
        this = *(TileExtra **)(pTVar8 + 0x28);
        goto LAB_00940330;
      }
    }
    else {
LAB_00940330:
      uVar14 = TileExtra::HasKeyToLock(this,(int)param_2,pTVar8);
      if ((uVar14 & 1) == 0) goto LAB_00940354;
    }
    FUN_010ee814(local_70," (`wPunch to collect``)",0x17);
  }
  else {
    IntToTimeSeconds(uVar4,true,false);
    plVar11 = (long *)FUN_010f03d0(&local_80,0,"\nReady in ",10);
    local_78 = *plVar11;
    *plVar11 = (long)&DAT_016128e8;
                    /* try { // try from 0094023c to 00a4026b has its CatchHandler @ 00940298 */
    FUN_010ee654(local_70,&local_78);
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009402f8 to 00a4031f has its CatchHandler @ 00940404 */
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
                    /* try { // try from 0094056c to 00a405b7 has its CatchHandler @ 0094056c
                       catch() { ... } // from try @ 0094056c with catch @ 0094056c
                       catch() { ... } // from try @ 009405c0 with catch @ 0094056c */
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0094026c to 00a4029f has its CatchHandler @ 0093ff84 */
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
                    /* catch(type#1 @ 00000000) { ... } // from try @ 00940540 with catch @ 0094055c
                        */
      }
    }
  }
LAB_00940354:
  ItemInfo::GetBaseName(SUB81(lVar10,0));
                    /* try { // try from 00940364 to 00a40393 has its CatchHandler @ 00940498 */
  plVar11 = (long *)FUN_010f03d0(&local_98,0,&DAT_0111e2d3,2);
  local_90 = *plVar11;
  *plVar11 = (long)&DAT_016128e8;
  plVar11 = (long *)FUN_010ee654(&local_90,local_70);
  local_88 = *plVar11;
  *plVar11 = (long)&DAT_016128e8;
  puVar12 = (undefined8 *)FUN_010ee814(&local_88,"``",2);
  *in_x8 = *puVar12;
  *puVar12 = &DAT_016128e8;
                    /* try { // try from 009403d0 to 00a403df has its CatchHandler @ 00940404 */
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
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0094045c to 00a4048b has its CatchHandler @ 0094049c */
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
                    /* catch(type#1 @ 00000000) { ... } // from try @ 009404e0 with catch @ 009404fc
                        */
    }
  }
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar13 = (int *)(local_98 + -8);
    do {
      iVar6 = *piVar13;
                    /* try { // try from 0094048c to 00a404a3 has its CatchHandler @ 009402a0 */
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
                    /* catch() { ... } // from try @ 009402f8 with catch @ 00940404
                       catch() { ... } // from try @ 009403d0 with catch @ 00940404 */
  if ((undefined8 *)(local_70[0] + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 0094045c with catch @ 0094049c */
                    /* catch() { ... } // from try @ 00940420 with catch @ 009404a0 */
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
LAB_00940408:
  if (lVar5 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00940420 to 00a4042f has its CatchHandler @ 009404a0 */
  return;
}
