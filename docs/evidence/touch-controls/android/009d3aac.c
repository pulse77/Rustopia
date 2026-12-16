/* HideTouchControls() */
void HideTouchControls(void)
{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined4 uVar5;
  Entity *pEVar6;
  int *piVar7;
  undefined1 auStack_60 [8];
  long local_58;
  undefined1 auStack_50 [8];
  long local_48 [2];
  long local_38;
  lVar4 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  pEVar6 = (Entity *)GetEntityRoot();
                    /* try { // try from 009d3ad8 to 00ad3b07 has its CatchHandler @ 009d5354 */
  FUN_010edbf8(local_48,"TouchControlsBG",auStack_50);
  pEVar6 = (Entity *)Entity::GetEntityByName(pEVar6,(string *)local_48);
  if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_48[0] + -8);
    do {
      iVar1 = *piVar7;
                    /* try { // try from 009d3ba4 to 00ad3baf has its CatchHandler @ 009d536c */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_48[0] + -0x18));
    }
  }
  if (pEVar6 != (Entity *)0x0) {
    uVar5 = GetTiming();
                    /* try { // try from 009d3b1c to 00ad3b2f has its CatchHandler @ 009d5044 */
    FadeOutAndKillEntity(pEVar6,1,500,1,uVar5);
                    /* try { // try from 009d3b34 to 00ad3b63 has its CatchHandler @ 009d4b10 */
    DisableAllButtonsEntity(pEVar6,true);
    FUN_010edbf8(&local_58,"OLDTOUCHCONTROLSBG",auStack_60);
    Entity::SetName(pEVar6,&local_58);
                    /* try { // try from 009d3b64 to 00ad3b7b has its CatchHandler @ 009d504c */
    if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_58 + -8);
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
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
  }
  if (lVar4 != local_38) {
    __stack_chk_fail();
  }
  return;
}