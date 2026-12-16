
/* WARNING: Removing unreachable block (ram,0x00c036a8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::UpdateSFXVolume(float) */

void __thiscall Background_DigitalRain::UpdateSFXVolume(Background_DigitalRain *this,float param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  App *this_00;
  int *piVar5;
  LoopingSound *this_01;
  float fVar6;
  undefined1 auStack_60 [8];
  long local_58 [2];
  long local_48;
  
  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00c02db0 with catch @ 00c035a4 */
  local_48 = ___stack_chk_guard;
  this_01 = *(LoopingSound **)(this + 0x138);
  if (this_01 != (LoopingSound *)0x0) {
    fVar6 = *(float *)(this + 0x98);
    this_00 = (App *)GetApp();
                    /* catch() { ... } // from try @ 00c02dec with catch @ 00c035ec */
    FUN_010edbf8(local_58,"music_vol",auStack_60);
                    /* catch() { ... } // from try @ 00c02e00 with catch @ 00c035f4 */
                    /* catch() { ... } // from try @ 00c02e14 with catch @ 00c035fc */
    piVar5 = (int *)App::GetVar(this_00,(string *)local_58);
    if (*piVar5 == 0) {
      *piVar5 = 1;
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
                    /* catch() { ... } // from try @ 00c02e4c with catch @ 00c03644 */
    LoopingSound::SetVolume(this_01,fVar6 * param_1 * (float)piVar5[4]);
                    /* catch() { ... } // from try @ 00c02e60 with catch @ 00c0364c */
                    /* catch() { ... } // from try @ 00c02e74 with catch @ 00c03654 */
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
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_58[0] + -0x18));
      }
    }
  }
  if (lVar4 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

