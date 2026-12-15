/* WARNING: Removing unreachable block (ram,0x00afa484) */
/* WARNING: Removing unreachable block (ram,0x00afa4a4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Clouds::Background_Clouds(Background*, std::string, eCloudMoveType, eCloudTintType) */

void __thiscall
Background_Clouds::Background_Clouds
          (Background_Clouds *this,undefined8 param_1,undefined8 param_3,undefined4 param_4,
          undefined4 param_5)

{
  SurfaceAnim *this_00;
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  int *piVar6;
  long local_70;
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  this_00 = (SurfaceAnim *)(this + 0x10);
  *(undefined ***)this = &PTR__Background_Clouds_0147e888;
  SurfaceAnim::SurfaceAnim(this_00);
  *(undefined8 *)(this + 0x90) = param_1;
  *(undefined4 *)(this + 0x48) = 2;
  uVar5 = GetApp();
  FUN_010f1568(&local_70,param_3);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)this_00,local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00afa134 with catch @ 00afa43c */
                    /* catch() { ... } // from try @ 00afa148 with catch @ 00afa444 */
    piVar6 = (int *)(local_68[0] + -8);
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
                    /* catch() { ... } // from try @ 00afa1f4 with catch @ 00afa49c */
      operator_delete((undefined8 *)(local_68[0] + -0x18));
                    /* catch() { ... } // from try @ 00afa278 with catch @ 00afa4a0 */
    }
  }
                    /* catch() { ... } // from try @ 00afa1cc with catch @ 00afa3e4 */
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_70 + -8);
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
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00afa208 with catch @ 00afa400 */
  SurfaceAnim::SetupAnim(this_00,1,1);
  *(undefined8 *)(this + 0x88) = 0;
  *(undefined4 *)(this + 8) = param_4;
  *(undefined4 *)(this + 0xc) = param_5;
  *(undefined4 *)(this + 0x80) = 0x32;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00afa11c with catch @ 00afa438 */
  return;
}
