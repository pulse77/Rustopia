/* WARNING: Removing unreachable block (ram,0x009409f4) */
/* WARNING: Removing unreachable block (ram,0x009409d4) */
/* WARNING: Removing unreachable block (ram,0x009409b4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetSpiritStorageString() */

void Tile::GetSpiritStorageString(void)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  long in_x0;
  long *plVar4;
  undefined8 *puVar5;
  undefined8 *in_x8;
  int *piVar6;
  int iVar7;
  long local_68;
  long local_60;
  long local_58;
  long local_50 [3];
  long local_38;

  lVar3 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (*(short *)(in_x0 + 4) == 0) {
                    /* try { // try from 00940884 to 00a40887 has its CatchHandler @ 0094096c */
    FUN_010edbf8();
                    /* try { // try from 00940888 to 00a40997 has its CatchHandler @ 009407ec */
  }
  else if (*(long *)(in_x0 + 0x28) == 0) {
    FUN_010edbf8();
  }
  else {
    iVar7 = *(int *)(*(long *)(in_x0 + 0x28) + 0x34) * 5;
    if (iVar7 < 0x65) {
      toString<int>(iVar7);
      plVar4 = (long *)FUN_010f03d0(&local_68,0,"`2Spirit Storage``\n",0x13);
      local_60 = *plVar4;
      *plVar4 = (long)&DAT_016128e8;
      puVar5 = (undefined8 *)FUN_010ee814(&local_60,"% of Capacity",0xd);
      *in_x8 = *puVar5;
      *puVar5 = &DAT_016128e8;
                    /* catch() { ... } // from try @ 00940820 with catch @ 00940910 */
      if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00940884 with catch @ 0094096c */
        piVar6 = (int *)(local_60 + -8);
        do {
          iVar7 = *piVar6;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
          if (bVar2) {
            *piVar6 = iVar7 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar7 < 1) {
                    /* catch() { ... } // from try @ 00940a40 with catch @ 00940a08 */
          operator_delete((undefined8 *)(local_60 + -0x18));
        }
      }
                    /* catch() { ... } // from try @ 00940834 with catch @ 00940918 */
      puVar5 = (undefined8 *)(local_68 + -0x18);
      if (puVar5 == &DAT_016128d0) goto LAB_00940928;
                    /* try { // try from 00940998 to 00a409c3 has its CatchHandler @ 00940998
                       catch() { ... } // from try @ 00940998 with catch @ 00940998
                       catch() { ... } // from try @ 009409c8 with catch @ 00940998 */
      piVar6 = (int *)(local_68 + -8);
      do {
        iVar7 = *piVar6;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar2) {
          *piVar6 = iVar7 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
    }
    else {
      toString<int>(iVar7);
                    /* try { // try from 009407ec to 00a4081f has its CatchHandler @ 009407ec
                       catch() { ... } // from try @ 009407ec with catch @ 009407ec
                       catch() { ... } // from try @ 00940840 with catch @ 009407ec
                       catch() { ... } // from try @ 00940888 with catch @ 009407ec */
      plVar4 = (long *)FUN_010f03d0(&local_58,0,"`2Spirit Storage``\n`4",0x15);
      local_50[0] = *plVar4;
      *plVar4 = (long)&DAT_016128e8;
                    /* try { // try from 00940820 to 00a40833 has its CatchHandler @ 00940910 */
      puVar5 = (undefined8 *)FUN_010ee814(local_50,"% of Capacity``\n`4RISK OF EXPLOSION``",0x25);
      *in_x8 = *puVar5;
      *puVar5 = &DAT_016128e8;
                    /* try { // try from 00940834 to 00a4083f has its CatchHandler @ 00940918 */
      if ((undefined8 *)(local_50[0] + -0x18) != &DAT_016128d0) {
        piVar6 = (int *)(local_50[0] + -8);
        do {
          iVar7 = *piVar6;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
          if (bVar2) {
            *piVar6 = iVar7 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar7 < 1) {
          operator_delete((undefined8 *)(local_50[0] + -0x18));
        }
      }
                    /* try { // try from 00940840 to 00a40883 has its CatchHandler @ 009407ec */
      puVar5 = (undefined8 *)(local_58 + -0x18);
      if (puVar5 == &DAT_016128d0) goto LAB_00940928;
      piVar6 = (int *)(local_58 + -8);
      do {
        iVar7 = *piVar6;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar2) {
          *piVar6 = iVar7 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
    }
                    /* try { // try from 009409c4 to 00a409c7 has its CatchHandler @ 009409f4 */
    if (iVar7 < 1) {
                    /* try { // try from 009409c8 to 00a40a07 has its CatchHandler @ 00940998 */
      operator_delete(puVar5);
    }
  }
LAB_00940928:
  if (lVar3 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
