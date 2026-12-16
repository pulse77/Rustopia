
/* WARNING: Removing unreachable block (ram,0x00afa1bc) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background::UpdateSFXVolume(float) */

void __thiscall Background::UpdateSFXVolume(Background *this,float param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  App *this_00;
  int *piVar5;
  float fVar6;
  undefined1 auStack_60 [8];
  long local_58 [2];
  long local_48;
  
  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  fVar6 = *(float *)(this + 0x98);
  this_00 = (App *)GetApp();
                    /* try { // try from 00afa0f4 to 00bfa0fb has its CatchHandler @ 00afa26c */
  FUN_010edbf8(local_58,"music_vol",auStack_60);
  piVar5 = (int *)App::GetVar(this_00,(string *)local_58);
                    /* try { // try from 00afa11c to 00bfa12f has its CatchHandler @ 00afa438 */
  if (*piVar5 == 0) {
    *piVar5 = 1;
                    /* try { // try from 00afa134 to 00bfa147 has its CatchHandler @ 00afa43c */
    piVar5[4] = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(piVar5 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(piVar5 + 10),(Variant *)piVar5);
    }
  }
                    /* try { // try from 00afa148 to 00bfa163 has its CatchHandler @ 00afa444 */
  LoopingSound::SetVolume((LoopingSound *)(this + 0x40),fVar6 * param_1 * (float)piVar5[4]);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_58[0] + -8);
    do {
      iVar1 = *piVar5;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar3) {
        *piVar5 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 00afa1cc to 00bfa1df has its CatchHandler @ 00afa3e4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  if (lVar4 == local_48) {
                    /* try { // try from 00afa18c to 00bfa1a7 has its CatchHandler @ 00afa26c */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

