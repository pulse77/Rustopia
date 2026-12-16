/* WARNING: Removing unreachable block (ram,0x0093fee8) */
/* WARNING: Removing unreachable block (ram,0x0093fea8) */
/* WARNING: Removing unreachable block (ram,0x0093ff28) */
/* WARNING: Removing unreachable block (ram,0x0093ff48) */
/* WARNING: Removing unreachable block (ram,0x0093fec8) */
/* WARNING: Removing unreachable block (ram,0x0093ff08) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetSolarCollectorString(int, World*) */

void Tile::GetSolarCollectorString(int param_1,World *param_2)

{
  byte bVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int iVar5;
  ulong uVar6;
  ulong uVar7;
  long *plVar8;
  undefined8 *puVar9;
  undefined8 *in_x8;
  int *piVar10;
  long local_88;
  long local_80;
  long local_78;
  long local_70;
  undefined1 *local_68;
  undefined1 auStack_60 [8];
  long local_58 [4];
  long local_38;

  lVar4 = ___stack_chk_guard;
  uVar6 = (ulong)(uint)param_1;
  local_38 = ___stack_chk_guard;
                    /* try { // try from 0093fba8 to 00a3fda7 has its CatchHandler @ 0093f868 */
  if (*(short *)(uVar6 + 4) == 0) {
    FUN_010edbf8();
  }
  else if (*(long *)(uVar6 + 0x28) == 0) {
    FUN_010edbf8();
  }
  else {
    FUN_010edbf8(local_58,"Solar Collector\n",auStack_60);
    local_68 = &DAT_016128e8;
    uVar7 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
    if (((uint)(uVar7 >> 7) & 0x1ffffff) < 0x2a3) {
      iVar5 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
      toString<unsigned_int>((uint)(iVar5 * 100) / 0x15180);
      plVar8 = (long *)FUN_010ee814(&local_78,"% charged",9);
      local_70 = *plVar8;
      *plVar8 = (long)&DAT_016128e8;
      FUN_010eec14(&local_68,&local_70);
      if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
        piVar10 = (int *)(local_70 + -8);
        do {
          iVar5 = *piVar10;
                    /* try { // try from 0093fe78 to 00a3fea7 has its CatchHandler @ 0093feac */
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
          if (bVar3) {
            *piVar10 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_70 + -0x18));
        }
      }
                    /* catch() { ... } // from try @ 0093f8b8 with catch @ 0093fcb8 */
      if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
        piVar10 = (int *)(local_78 + -8);
        do {
          iVar5 = *piVar10;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
          if (bVar3) {
            *piVar10 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 0093fa74 with catch @ 0093ff54 */
                    /* catch() { ... } // from try @ 0093fb78 with catch @ 0093ff58 */
        if (iVar5 < 1) {
                    /* catch() { ... } // from try @ 0093f92c with catch @ 0093ff5c */
                    /* catch() { ... } // from try @ 0093fa3c with catch @ 0093ff60 */
          operator_delete((undefined8 *)(local_78 + -0x18));
                    /* catch() { ... } // from try @ 0093fb40 with catch @ 0093ff64 */
        }
      }
    }
    else {
      FUN_010f01cc(&local_68,"Fully charged!",0xe);
    }
    bVar1 = *(byte *)(*(long *)(uVar6 + 0x28) + 9);
    if ((bVar1 & 0x18) != 0x18) {
      if ((bVar1 & 0x18) == 0) {
        FUN_010ee814(local_58,"`4Disabled.``\n",0xe);
      }
      else if ((bVar1 >> 3 & 1) == 0) {
        if ((bVar1 >> 4 & 1) != 0) {
                    /* catch() { ... } // from try @ 0093f9c8 with catch @ 0093fcf8 */
          FUN_010ee814(local_58,"`1Only works when planting``\n",0x1d);
        }
      }
      else {
        FUN_010ee814(local_58,"`1Only works when splicing``\n",0x1d);
      }
    }
                    /* catch() { ... } // from try @ 0093fad4 with catch @ 0093fd30 */
    FUN_00835f14(&local_88,"`2",local_58);
    plVar8 = (long *)FUN_010ee654(&local_88,&local_68);
    local_80 = *plVar8;
    *plVar8 = (long)&DAT_016128e8;
    puVar9 = (undefined8 *)FUN_010ee814(&local_80,"``",2);
    *in_x8 = *puVar9;
    *puVar9 = &DAT_016128e8;
    if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
      piVar10 = (int *)(local_80 + -8);
      do {
                    /* try { // try from 0093fde0 to 00a3fe0f has its CatchHandler @ 0093fe14 */
        iVar5 = *piVar10;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar3) {
          *piVar10 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
                    /* catch() { ... } // from try @ 0093fb00 with catch @ 0093febc */
        operator_delete((undefined8 *)(local_80 + -0x18));
      }
    }
                    /* catch() { ... } // from try @ 0093f8a0 with catch @ 0093fd80 */
                    /* catch() { ... } // from try @ 0093f8ec with catch @ 0093fd84 */
    if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
      piVar10 = (int *)(local_88 + -8);
      do {
        iVar5 = *piVar10;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar3) {
          *piVar10 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
                    /* try { // try from 0093fee0 to 00a3feeb has its CatchHandler @ 0093ff80 */
        operator_delete((undefined8 *)(local_88 + -0x18));
      }
    }
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 0093f9b0 with catch @ 0093fe18 */
                    /* catch() { ... } // from try @ 0093f9fc with catch @ 0093fe1c */
      piVar10 = (int *)(local_68 + -8);
      do {
        iVar5 = *piVar10;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar3) {
          *piVar10 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete(local_68 + -0x18);
      }
    }
                    /* try { // try from 0093fda8 to 00a3fdb3 has its CatchHandler @ 0093ff78 */
    if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0093fe40 to 00a3fe4b has its CatchHandler @ 0093ff7c */
      piVar10 = (int *)(local_58[0] + -8);
      do {
        iVar5 = *piVar10;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar10,0x10);
        if (bVar3) {
          *piVar10 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* try { // try from 0093ff18 to 00a3ff47 has its CatchHandler @ 0093ff4c */
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_58[0] + -0x18));
      }
    }
  }
  if (lVar4 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
