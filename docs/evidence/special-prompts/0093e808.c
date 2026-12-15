/* WARNING: Removing unreachable block (ram,0x0093e9a8) */
/* WARNING: Removing unreachable block (ram,0x0093e988) */
/* WARNING: Removing unreachable block (ram,0x0093e9c8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetSteamEngineString(int, World*) */

void Tile::GetSteamEngineString(int param_1,World *param_2)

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
  local_38 = ___stack_chk_guard;
                    /* try { // try from 0093e830 to 00a3e83b has its CatchHandler @ 0093e8f4 */
  if (*(short *)((ulong)(uint)param_1 + 4) == 0) {
                    /* catch() { ... } // from try @ 0093e830 with catch @ 0093e8f4 */
    FUN_010edbf8();
  }
  else {
                    /* try { // try from 0093e83c to 00a3e883 has its CatchHandler @ 0093e7fc */
    iVar4 = TileExtra::GetGrowth(*(TileExtra **)((ulong)(uint)param_1 + 0x28));
    local_50[0] = &DAT_016128e8;
    toString<int>(iVar4);
    plVar5 = (long *)FUN_010f03d0(&local_68,0,"`4Steam Engine``\n",0x11);
    local_60 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
                    /* try { // try from 0093e884 to 00a3e88f has its CatchHandler @ 0093e948 */
                    /* try { // try from 0093e890 to 00a3e96f has its CatchHandler @ 0093e7fc */
    plVar5 = (long *)FUN_010ee814(&local_60," degrees``",10);
    local_58 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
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
                    /* try { // try from 0093e9a0 to 00a3e9b3 has its CatchHandler @ 0093f0e0 */
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
    if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 0093e884 with catch @ 0093e948 */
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
                    /* try { // try from 0093e9b8 to 00a3e9eb has its CatchHandler @ 0093ef74 */
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_60 + -0x18));
      }
    }
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
      piVar6 = (int *)(local_68 + -8);
                    /* catch() { ... } // from try @ 0093eaac with catch @ 0093e970
                       catch() { ... } // from try @ 0093eacc with catch @ 0093e970
                       catch() { ... } // from try @ 0093ebf8 with catch @ 0093e970
                       catch() { ... } // from try @ 0093ec18 with catch @ 0093e970
                       catch() { ... } // from try @ 0093ec48 with catch @ 0093e970
                       catch() { ... } // from try @ 0093ec84 with catch @ 0093e970
                       catch() { ... } // from try @ 0093ecd4 with catch @ 0093e970 */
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
        operator_delete((undefined8 *)(local_68 + -0x18));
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
