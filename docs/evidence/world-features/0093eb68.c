/* WARNING: Removing unreachable block (ram,0x0093eda8) */
/* WARNING: Removing unreachable block (ram,0x0093ede8) */
/* WARNING: Removing unreachable block (ram,0x0093ee08) */
/* WARNING: Removing unreachable block (ram,0x0093edc8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetMagicEggString(int, World*) */

void Tile::GetMagicEggString(int param_1,World *param_2)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  uint uVar4;
  int iVar5;
  ulong uVar6;
  long *plVar7;
  undefined8 *puVar8;
  undefined8 *in_x8;
  int *piVar9;
  long local_78;
  long local_70;
  long local_68;
  undefined1 auStack_60 [8];
  long local_58 [4];
  long local_38;

  lVar3 = ___stack_chk_guard;
                    /* try { // try from 0093eb68 to 00a3eb93 has its CatchHandler @ 0093f05c */
  uVar6 = (ulong)(uint)param_1;
  local_38 = ___stack_chk_guard;
  if (*(short *)(uVar6 + 4) == 0) {
    FUN_010edbf8();
  }
  else if (*(long *)(uVar6 + 0x28) == 0) {
    FUN_010edbf8();
  }
  else {
                    /* try { // try from 0093ebb4 to 00a3ebc7 has its CatchHandler @ 0093f130 */
    FUN_010edbf8(local_58,"Bunny Egg\n",auStack_60);
    uVar4 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
    if (uVar4 < 1000) {
                    /* try { // try from 0093ec18 to 00a3ec43 has its CatchHandler @ 0093e970 */
      iVar5 = TileExtra::GetGrowth(*(TileExtra **)(uVar6 + 0x28));
      toString<unsigned_int>((uint)(iVar5 * 100) / 1000);
                    /* try { // try from 0093ec44 to 00a3ec47 has its CatchHandler @ 0093f114 */
                    /* try { // try from 0093ec48 to 00a3ec6b has its CatchHandler @ 0093e970 */
      plVar7 = (long *)FUN_010ee814(&local_70,"% of maximum size",0x11);
      local_68 = *plVar7;
      *plVar7 = (long)&DAT_016128e8;
                    /* try { // try from 0093ec6c to 00a3ec73 has its CatchHandler @ 0093f138 */
      FUN_010ee654(local_58,&local_68);
                    /* try { // try from 0093ec7c to 00a3ec83 has its CatchHandler @ 0093f140 */
                    /* try { // try from 0093ec84 to 00a3ec9f has its CatchHandler @ 0093e970 */
      if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
        piVar9 = (int *)(local_68 + -8);
        do {
          iVar5 = *piVar9;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar2) {
            *piVar9 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_68 + -0x18));
        }
      }
      if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
        piVar9 = (int *)(local_70 + -8);
        do {
          iVar5 = *piVar9;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar2) {
            *piVar9 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_70 + -0x18));
        }
      }
    }
    else {
                    /* try { // try from 0093ebc8 to 00a3ebf7 has its CatchHandler @ 0093f094 */
      FUN_010ee814(local_58,&DAT_0111e2a7,0x19);
    }
                    /* try { // try from 0093eca0 to 00a3ecb3 has its CatchHandler @ 0093f11c */
    FUN_00835f14(&local_78,&DAT_0111e2d3,local_58);
                    /* try { // try from 0093ecb8 to 00a3ecd3 has its CatchHandler @ 0093ef28 */
    puVar8 = (undefined8 *)FUN_010ee814(&local_78,"``",2);
    *in_x8 = *puVar8;
                    /* try { // try from 0093ecd4 to 00a3f173 has its CatchHandler @ 0093e970 */
    *puVar8 = &DAT_016128e8;
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_78 + -8);
      do {
        iVar5 = *piVar9;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar2) {
          *piVar9 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
      piVar9 = (int *)(local_58[0] + -8);
      do {
        iVar5 = *piVar9;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar9,0x10);
        if (bVar2) {
          *piVar9 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_58[0] + -0x18));
      }
    }
  }
  if (lVar3 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
