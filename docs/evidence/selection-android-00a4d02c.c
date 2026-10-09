
/* WARNING: Removing unreachable block (ram,0x00a4d114) */
/* WARNING: Removing unreachable block (ram,0x00a4d134) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldSelectLaunch(Entity*, std::string) */

void WorldSelectLaunch(long param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int *piVar5;
  undefined1 auStack_58 [8];
  long local_50;
  long local_48 [2];
  long local_38;

                    /* catch() { ... } // from try @ 00a4cd50 with catch @ 00a4d02c */
  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00a4d1b4 with catch @ 00a4d030 */
  local_38 = ___stack_chk_guard;
  FUN_010f1568(local_48);
  RequestJoinWorld(local_48);
  if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_48[0] + -8);
    do {
                    /* try { // try from 00a4d0dc to 00b4d1b3 has its CatchHandler @ 00a4d210 */
      iVar1 = *piVar5;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_48[0] + -0x18));
    }
  }
  FUN_010edbf8(&local_50,"Start",auStack_58);
  DisableEntityButtonByName((string *)&local_50,*(Entity **)(param_1 + 0xd8));
  if ((undefined8 *)(local_50 + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_50 + -8);
    do {
      iVar1 = *piVar5;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_50 + -0x18));
    }
  }
                    /* try { // try from 00a4d0b0 to 00b4d0bb has its CatchHandler @ 00a4d228 */
  if (lVar4 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
