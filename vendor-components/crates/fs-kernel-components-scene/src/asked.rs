//! Pattern: Value Object – what the block asks a module for.

use fs_interfaces::object::Disclosure;
use fs_kernel_scene_stage::vocabulary::field;

/// What the block asks a module for: the scene fields and the name.
pub(crate) fn asked() -> Disclosure {
    Disclosure::only([
        "name",
        field::KIND,
        field::MODEL,
        field::GENERATOR,
        field::RECIPE,
        field::FORM,
        field::SIZE,
        field::COLOR,
        field::PLACE,
        field::LABEL,
        field::BODY,
        field::CLIP,
        field::BACKGROUND,
        field::AMBIENT,
        field::CAMERA_CONTROL,
        field::CAMERA_YFOV,
        field::LIGHT_TYPE,
        field::LIGHT_INTENSITY,
        field::LIGHT_COLOR,
    ])
}
