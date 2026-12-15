/* WARNING: Removing unreachable block (ram,0x00afb0ac) */
/* WARNING: Removing unreachable block (ram,0x00afb06c) */
/* WARNING: Removing unreachable block (ram,0x00afb02c) */
/* WARNING: Removing unreachable block (ram,0x00afb00c) */
/* WARNING: Removing unreachable block (ram,0x00afb04c) */
/* WARNING: Removing unreachable block (ram,0x00afb08c) */
/* WARNING: Removing unreachable block (ram,0x00afb0cc) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Sunset::Background_Sunset() */

void __thiscall Background_Sunset::Background_Sunset(Background_Sunset *this)

{
  Surface *this_00;
  SurfaceAnim *this_01;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  Background_Clouds *pBVar6;
  int *piVar7;
  undefined1 auStack_b8 [8];
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
                    /* try { // try from 00afad0c to 00bfad17 has its CatchHandler @ 00afebbc */
  Background::Background((Background *)this);
  *(undefined ***)this = &PTR__Background_Sunset_0147e8d0;
  Surface::Surface((Surface *)(this + 0xa8));
  this_00 = (Surface *)(this + 0x108);
  Surface::Surface(this_00);
  this_01 = (SurfaceAnim *)(this + 0x168);
                    /* try { // try from 00afad44 to 00bfad73 has its CatchHandler @ 00afea54 */
  SurfaceAnim::SurfaceAnim(this_01);
  this[0x19] = (Background_Sunset)0x0;
  *(undefined4 *)(this + 0xe0) = 0;
  uVar5 = GetApp();
  FUN_010edbf8(&local_70,"game/sunset.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)(this + 0xa8),local_68,0);
                    /* try { // try from 00afad94 to 00bfad9f has its CatchHandler @ 00afd64c */
                    /* try { // try from 00afada0 to 00bfadb3 has its CatchHandler @ 00afde60 */
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_68[0] + -8);
                    /* try { // try from 00afaf1c to 00bfaf2f has its CatchHandler @ 00afdf28 */
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00afb01c to 00bfb03f has its CatchHandler @ 00afd64c */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_70 + -8);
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
                    /* try { // try from 00afb040 to 00bfb053 has its CatchHandler @ 00afdfc4 */
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
                    /* try { // try from 00afadb4 to 00bfadc7 has its CatchHandler @ 00afde68 */
  *(undefined4 *)(this + 0x140) = 0;
  Surface::SetSmoothing(this_00,false);
  uVar5 = GetApp();
                    /* try { // try from 00afadc8 to 00bfaddb has its CatchHandler @ 00afde70 */
                    /* try { // try from 00afaddc to 00bfadef has its CatchHandler @ 00afde78 */
  FUN_010edbf8(&local_88,"game/sunset_water.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar5,&local_88);
                    /* try { // try from 00afadf0 to 00bfae17 has its CatchHandler @ 00afde80 */
  Surface::LoadFile(this_00,&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00afaf5c to 00bfaf6f has its CatchHandler @ 00afdf30 */
    piVar7 = (int *)(local_80 + -8);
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
      operator_delete((undefined8 *)(local_80 + -0x18));
                    /* try { // try from 00afb068 to 00bfb07b has its CatchHandler @ 00afdfd4 */
    }
  }
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 00afaf98 to 00bfafa3 has its CatchHandler @ 00afebc0 */
    } while (cVar2 != '\0');
                    /* try { // try from 00afb07c to 00bfb08f has its CatchHandler @ 00afdfdc */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1a0) = 1;
  uVar5 = GetApp();
  FUN_010edbf8(&local_a0,"game/sun.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
                    /* try { // try from 00afae58 to 00bfae6b has its CatchHandler @ 00afdee8 */
  Surface::LoadFile((Surface *)this_01,&local_98,0);
                    /* try { // try from 00afae70 to 00bfae87 has its CatchHandler @ 00afd7b8 */
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_98 + -8);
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
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a0 + -8);
                    /* try { // try from 00afafd0 to 00bfafff has its CatchHandler @ 00afea58 */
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
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
                    /* try { // try from 00afae88 to 00bfae9b has its CatchHandler @ 00afdef0 */
  SurfaceAnim::SetupAnim(this_01,1,1);
  pBVar6 = operator_new(0x98);
                    /* try { // try from 00afae9c to 00bfaefb has its CatchHandler @ 00afd918 */
  FUN_010edbf8(&local_b0,"game/cloud_red.rttex",auStack_b8);
  Background_Clouds::Background_Clouds(pBVar6,this,&local_b0,0,1);
  *(Background_Clouds **)(this + 0xa0) = pBVar6;
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_b0 + -8);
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
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
