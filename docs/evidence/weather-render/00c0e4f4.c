/* Background_Surgery::Update() */

void __thiscall Background_Surgery::Update(Background_Surgery *this)

{
  (**(code **)(**(long **)(this + 0xa8) + 0x18))();
                    /* WARNING: Could not recover jumptable at 0x00c0e528. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(**(long **)(this + 0xb0) + 0x18))();
  return;
}
