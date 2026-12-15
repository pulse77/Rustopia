/* WARNING: Removing unreachable block (ram,0x00c017a8) */
/* WARNING: Removing unreachable block (ram,0x00c017c8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::Background_DigitalRain() */

void __thiscall Background_DigitalRain::Background_DigitalRain(Background_DigitalRain *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_DigitalRain_014881e0;
  *(undefined8 *)(this + 0xa8) = 0;
  *(undefined8 *)(this + 0xc0) = 0;
  *(undefined8 *)(this + 200) = 0;
  *(undefined8 *)(this + 0xd0) = 0;
  *(undefined8 *)(this + 0xb0) = 0;
  *(undefined8 *)(this + 0xb8) = 0;
  *(undefined8 *)(this + 0xa0) = 0;
  Surface::Surface((Surface *)(this + 0xd8));
  *(undefined8 *)(this + 0x138) = 0;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x110) = 0;
  uVar5 = GetApp();
  FUN_010edbf8(&local_60,"game/drain_skybg.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar5,&local_60);
  Surface::LoadFile((Surface *)(this + 0xd8),local_58,0);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c01764 to 00d017af has its CatchHandler @ 00c01764
                       catch() { ... } // from try @ 00c01764 with catch @ 00c01764
                       catch() { ... } // from try @ 00c01a84 with catch @ 00c01764 */
    piVar6 = (int *)(local_58[0] + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00c017bc to 00d017c3 has its CatchHandler @ 00c01e58 */
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_60 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00c017e0 to 00d017f3 has its CatchHandler @ 00c01e0c */
      operator_delete((undefined8 *)(local_60 + -0x18));
    }
  }
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
