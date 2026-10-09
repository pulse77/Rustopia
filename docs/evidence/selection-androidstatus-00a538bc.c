
/* WARNING: Removing unreachable block (ram,0x00a539e4) */
/* WARNING: Removing unreachable block (ram,0x00a53a04) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ValidateWorldName(std::string) */

void ValidateWorldName(undefined8 param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long *plVar5;
  long lVar6;
  int *piVar7;
  long local_40;
  long local_38 [2];
  long local_28;

  lVar4 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  LogMsg("Validing World Now %s",worldToValidate);
  isCallInProgress = 1;
  FUN_00835f14(&local_40,"action|validate_world\nname|",param_1);
                    /* try { // try from 00a53924 to 00b539b3 has its CatchHandler @ 00a51b24 */
  plVar5 = (long *)FUN_010ee814(&local_40,"\n",1);
  local_38[0] = *plVar5;
  *plVar5 = (long)&DAT_016128e8;
  lVar6 = GetApp();
  SendPacket(3,local_38,*(undefined8 *)(*(long *)(lVar6 + 0xe88) + 0xe8));
  if ((undefined8 *)(local_38[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_38[0] + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 00a539b4 to 00b53a7f has its CatchHandler @ 00a559c4 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_38[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_40 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_40 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_40 + -0x18));
    }
  }
  if (lVar4 != local_28) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
