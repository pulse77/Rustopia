
/* WARNING: Removing unreachable block (ram,0x00a53bc0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldNameValidatedFromServer(std::string, int) */

void WorldNameValidatedFromServer(undefined8 param_1,undefined4 param_2)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  BaseApp *this;
  int *piVar5;
  long local_48 [2];
  long local_38;

  lVar4 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  isCallInProgress = 0;
  this = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(this);
  lastValidatedWorldTime = GetTick();
  FUN_010f16e8(&lastValidatedWorld,param_1);
  FUN_010f1568(local_48,param_1);
  ChangeStatus(local_48,param_2,0);
  if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00a53ba4 to 00b53bb3 has its CatchHandler @ 00a55df8 */
    piVar5 = (int *)(local_48[0] + -8);
    do {
      iVar1 = *piVar5;
                    /* try { // try from 00a53bb4 to 00b53c3b has its CatchHandler @ 00a51b24 */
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
  if (lVar4 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00a53b90 to 00b53ba3 has its CatchHandler @ 00a55df4 */
  return;
}
