
/* Background_Customizable::AddMidgroundObject(Background_Customizable::RenderObject) */

void __thiscall
Background_Customizable::AddMidgroundObject(Background_Customizable *this,RenderObject *param_2)

{
                    /* catch() { ... } // from try @ 00b0c3a0 with catch @ 00b0d8e4 */
                    /* catch() { ... } // from try @ 00b0bd88 with catch @ 00b0d8ec */
                    /* catch() { ... } // from try @ 00b0bd9c with catch @ 00b0d8f4 */
  if (*(RenderObject **)(this + 0x240) != *(RenderObject **)(this + 0x248)) {
    RenderObject::RenderObject(*(RenderObject **)(this + 0x240),param_2);
    *(long *)(this + 0x240) = *(long *)(this + 0x240) + 0x428;
    return;
  }
  std::
  vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
  ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
            ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
              *)(this + 0x238),param_2);
  return;
}

