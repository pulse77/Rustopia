/* WARNING: Removing unreachable block (ram,0x0093e648) */
/* WARNING: Removing unreachable block (ram,0x0093e628) */
/* WARNING: Removing unreachable block (ram,0x0093e668) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetForgeString(int, World*) */

void Tile::GetForgeString(int param_1,World *param_2)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  long *plVar5;
  undefined8 *in_x8;
  int *piVar6;
  long local_68;
  long local_60;
  long local_58;
  undefined1 *local_50 [3];
  long local_38;

  lVar3 = ___stack_chk_guard;
                    /* try { // try from 0093e4a8 to 00a3e4b7 has its CatchHandler @ 0093e540 */
                    /* try { // try from 0093e4b8 to 00a3e4c3 has its CatchHandler @ 0093e570 */
                    /* try { // try from 0093e4c4 to 00a3e613 has its CatchHandler @ 0093e3c0 */
  local_38 = ___stack_chk_guard;
  if (*(short *)((ulong)(uint)param_1 + 4) == 0) {
    FUN_010edbf8();
  }
  else {
    iVar4 = TileExtra::GetGrowth(*(TileExtra **)((ulong)(uint)param_1 + 0x28));
    local_50[0] = &DAT_016128e8;
    toString<int>(iVar4);
    plVar5 = (long *)FUN_010f03d0(&local_68,0,&DAT_0111e274,10);
    local_60 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
    plVar5 = (long *)FUN_010ee814(&local_60," degrees``",10);
    local_58 = *plVar5;
                    /* catch() { ... } // from try @ 0093e4a0 with catch @ 0093e538 */
    *plVar5 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 0093e4a8 with catch @ 0093e540 */
    FUN_010eec14(local_50,&local_58);
    if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_58 + -8);
      do {
        iVar4 = *piVar6;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar2) {
          *piVar6 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
    if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_60 + -8);
      do {
        iVar4 = *piVar6;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar2) {
          *piVar6 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
                    /* try { // try from 0093e658 to 00a3e65f has its CatchHandler @ 0093e6f0 */
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_60 + -0x18));
      }
    }
                    /* catch() { ... } // from try @ 0093e4b8 with catch @ 0093e570 */
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_68 + -8);
      do {
                    /* catch() { ... } // from try @ 0093e684 with catch @ 0093e614
                       catch() { ... } // from try @ 0093e6c0 with catch @ 0093e614
                       catch() { ... } // from try @ 0093e73c with catch @ 0093e614 */
        iVar4 = *piVar6;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar6,0x10);
        if (bVar2) {
          *piVar6 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
                    /* try { // try from 0093e674 to 00a3e683 has its CatchHandler @ 0093e6f8 */
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_68 + -0x18));
                    /* try { // try from 0093e684 to 00a3e6af has its CatchHandler @ 0093e614 */
      }
    }
    *in_x8 = local_50[0];
  }
  if (lVar3 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
