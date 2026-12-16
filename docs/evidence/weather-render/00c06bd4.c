/* WARNING: Removing unreachable block (ram,0x00c06ed8) */
/* WARNING: Removing unreachable block (ram,0x00c06e98) */
/* WARNING: Removing unreachable block (ram,0x00c06eb8) */
/* WARNING: Removing unreachable block (ram,0x00c06ef8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_IceAge::Init(bool) */

void Background_IceAge::Init(bool param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  Background_Customizable *this;
  int *piVar5;
  code *pcVar6;
  float fVar7;
  float local_dc;
  float local_d4;
  undefined4 local_d0;
  float local_cc;
  undefined1 auStack_c8 [8];
  long local_c0;
  float local_b4;
  float local_ac;
  undefined4 local_a8;
  float local_a4;
  undefined1 auStack_a0 [8];
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  float local_70;
  float local_68;
  long local_58;

  lVar4 = ___stack_chk_guard;
  this = (Background_Customizable *)(ulong)param_1;
  local_58 = ___stack_chk_guard;
  Background_Customizable::SetBackColor(this,0xf28224ff);
  GetScreenRect();
  pcVar6 = *(code **)(*(long *)this + 0x48);
  FUN_010edbf8(&local_78,"game/icebg_skybg.rttex",auStack_80);
  fVar7 = (local_68 - local_70) * 0.0009765625;
  (*pcVar6)(fVar7,0x3f933333,this,0,&local_78);
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar5;
                    /* try { // try from 00c06e20 to 00d06e27 has its CatchHandler @ 00c076b0 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
                    /* try { // try from 00c06eb0 to 00d06ebb has its CatchHandler @ 00c07858 */
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  pcVar6 = *(code **)(*(long *)this + 0x50);
                    /* try { // try from 00c06c94 to 00d06ce3 has its CatchHandler @ 00c06c94
                       catch() { ... } // from try @ 00c06c94 with catch @ 00c06c94
                       catch() { ... } // from try @ 00c07178 with catch @ 00c06c94 */
  FUN_010edbf8(&local_88,"game/icebg_1.rttex",auStack_90);
  (*pcVar6)(fVar7,0x3f0ccccd,this,1,&local_88);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_88 + -8);
    do {
                    /* try { // try from 00c06e3c to 00d06e4b has its CatchHandler @ 00c077f8 */
      iVar1 = *piVar5;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  pcVar6 = *(code **)(*(long *)this + 0x40);
                    /* try { // try from 00c06ce4 to 00d06ceb has its CatchHandler @ 00c07728 */
  FUN_010edbf8(&local_98,"game/icebg_2.rttex",auStack_a0);
  GetScreenRect();
                    /* try { // try from 00c06d00 to 00d06d13 has its CatchHandler @ 00c076b0 */
  local_a8 = 0;
  local_a4 = (local_ac - local_b4) * 0.95;
                    /* try { // try from 00c06d14 to 00d06d27 has its CatchHandler @ 00c07730 */
                    /* try { // try from 00c06d28 to 00d06d37 has its CatchHandler @ 00c07738 */
  (*pcVar6)(fVar7,0x41f00000,this,900,2,&local_98,0xffffffff,&local_a8,0);
                    /* try { // try from 00c06d38 to 00d06d47 has its CatchHandler @ 00c07740 */
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00c06e50 to 00d06e5b has its CatchHandler @ 00c07800 */
    piVar5 = (int *)(local_98 + -8);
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
      operator_delete((undefined8 *)(local_98 + -0x18));
                    /* try { // try from 00c06ef4 to 00d06f17 has its CatchHandler @ 00c076ec */
    }
  }
  pcVar6 = *(code **)(*(long *)this + 0x40);
  FUN_010edbf8(&local_c0,"game/icebg_3.rttex",auStack_c8);
  GetScreenRect();
                    /* try { // try from 00c06d70 to 00d06d7b has its CatchHandler @ 00c076b0 */
  local_d0 = 0;
  local_cc = (local_d4 - local_dc) * 1.1;
                    /* try { // try from 00c06d88 to 00d06dab has its CatchHandler @ 00c076b8 */
  (*pcVar6)(fVar7,0x42480000,this,800,3,&local_c0,0xffffffff,&local_d0,0);
                    /* try { // try from 00c06dc0 to 00d06dc7 has its CatchHandler @ 00c076b0 */
  if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_c0 + -8);
                    /* try { // try from 00c06e80 to 00d06e87 has its CatchHandler @ 00c076b0 */
    do {
      iVar1 = *piVar5;
                    /* try { // try from 00c06e88 to 00d06e9b has its CatchHandler @ 00c07848 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c0 + -0x18));
    }
  }
                    /* try { // try from 00c06dc8 to 00d06ddb has its CatchHandler @ 00c07798 */
  PopulateAurora((Background_IceAge *)this,fVar7);
                    /* try { // try from 00c06ddc to 00d06deb has its CatchHandler @ 00c077a0 */
  Background_Customizable::Init(param_1);
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00c06dec to 00d06dfb has its CatchHandler @ 00c077a8 */
  return;
}
